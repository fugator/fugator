"""Scratch: plays the show "Nachtmeer" on Windows with the folder that pack.py built, as Johannes will.

    python probe/show.py PACKAGE FUGATOR.zip NACHTMEER.zip PICTURES [BEISPIEL-SHOWS.zip]

PACKAGE is engine/package of main, whose desktop.py and trial.py this uses. No device is needed: it hears the lamps
(sACN) and is the phone (OSC) itself. The last line is `Result: ok` or `Result: failed`.
"""
import os, pathlib, re, socket, struct, sys, tempfile, threading, time, zipfile

sys.path.insert(0, sys.argv[1])
import desktop
import trial

holds, Failed = trial.holds, trial.Failed


class Lamps(threading.Thread):
    """What comes over sACN at universe 1: when, and the first channels."""
    def __init__(self):
        super().__init__(daemon=True)
        self.heard = []
        self.socket = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.socket.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.socket.bind(('', 5568))
        # On the way that goes out by itself, and on the computer's own.
        for own in ('0.0.0.0', '127.0.0.1'):
            try:
                self.socket.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP,
                                       socket.inet_aton('239.255.0.1') + socket.inet_aton(own))
            except OSError as why:
                print('sACN on', own, why)
        self.start()

    def run(self):
        while True:
            got = self.socket.recv(2000)
            if len(got) > 145 and got[4:13] == b'ASC-E1.17' and struct.unpack('>H', got[113:115]) == (1,):
                self.heard.append((time.time(), tuple(got[126:145])))

    def since(self, begin):
        return [channels for when, channels in self.heard if when >= begin]


class Box(threading.Thread):
    """A box that takes Art-Net, on this computer at 127.0.0.2: it answers questions and hears its light."""
    HERE = '127.0.0.2'

    def __init__(self, universe=0):
        super().__init__(daemon=True)
        self.universe, self.heard, self.questions = universe, [], []
        self.light = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        try:
            self.light.bind((self.HERE, 6454))
        except OSError as why:
            print('beside the program only with SO_REUSEADDR:', why)
            self.light.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            self.light.bind((self.HERE, 6454))
        self.light.settimeout(1)
        self.start()

    def hears_questions(self):
        """On the way that goes out by itself, where the question to everyone goes. The program listens there, too."""
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as out:
            out.connect(('192.0.2.1', 9))
            own = out.getsockname()[0]
        asked = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        asked.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        asked.bind((own, 6454))

        def hears():
            while True:
                got, whom = asked.recvfrom(2000)
                if got.startswith(b'Art-Net\0\0\x20'):
                    self.questions.append((time.time(), whom))
        threading.Thread(target=hears, daemon=True).start()
        return own

    def answers(self):
        got = bytearray(239)
        got[:10], got[10:14], got[14:16] = b'Art-Net\0\0\x21', socket.inet_aton(self.HERE), struct.pack('<H', 6454)
        got[18], got[19], got[190] = self.universe >> 8, self.universe >> 4 & 15, self.universe & 15
        got[26:30], got[173], got[174], got[182] = b'Test', 1, 0x80, 0x80
        self.light.sendto(got, ('127.0.0.1', 6454))

    def run(self):
        while True:
            try:
                got = self.light.recv(2000)
            except OSError:
                continue
            if got.startswith(b'Art-Net\0\0\x50'):
                self.heard.append((time.time(), struct.unpack('<H', got[14:16])[0], tuple(got[18:37])))

    def since(self, begin):
        return [(universe, channels) for when, universe, channels in self.heard if when >= begin]


def osc(address, *numbers):
    def text(of):
        of = of.encode() + b'\0'
        return of + b'\0' * (-len(of) % 4)
    packet = text(address) + text(',' + 'f' * len(numbers)) + b''.join(struct.pack('>f', n) for n in numbers)
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as out:
        out.sendto(packet, ('127.0.0.1', 9000))


EXAMPLES = {
    '1-was-kommt-an': [('right', 0x27), ('a', ord('A'))],
    '2-pult-und-licht': [('1', ord('1')), ('3', ord('3')), ('4', ord('4'))],
    '3-kamera': [(of, ord(of)) for of in '12345'],
    '4-klang-und-bild': [('space', 0x20)],
}


class Show(trial.Window):
    def __init__(self, folder, pictures, lamps):
        super().__init__(folder, pictures)
        self.program, self.lamps = folder / 'nachtmeer' / '1-nachtmeer.fuga', lamps
        self.record = folder / 'abend.fuga'

    def waits(self, until, says, seconds=20):
        # The computers at GitHub differ by a factor of two, and the show needs seconds for a tick there.
        return super().waits(until, says, seconds * 3)

    def steps(self):
        only = pathlib.Path(__file__).with_name('show') / 'only.txt'
        only = only.read_text(encoding='utf-8').split('\n') if only.exists() else None
        # `first page` does it, too, but may be left out.
        desktop.sized(*trial.SCREEN)
        steps, last = [], False
        for name, step in self.all_steps():
            # `close` belongs to what it closes.
            last = last if name == 'close' else only is None or name in only
            if last or name == 'close' and steps and steps[-1][0] != 'close':
                steps.append((name, step))
        return steps

    def all_steps(self):
        return [('first page', self.opens), ('HIER STARTEN', self.finds), ('close', self.closes),
                ('with a recording', self.begins), ('space', self.space), ('keys', self.keys), ('lightning', self.flash),
                ('the lamps', self.lights), ('the phone', self.phone), ('Art-Net', self.art_net), ('free play', self.free),
                ('a changed file', self.changed), ('a wrong file', self.wrong),
                ('its cues', self.its_cues), ('its panic', self.its_panic), ('F11', self.fills),
                ('back to waiting', self.waiting), ('close', self.closes), ('full HD', self.large), ('close', self.closes),
                # A computer without a graphics card needs more than ten minutes for the four of the show.
                *([('without a camera', self.camera), ('close', self.closes), ('cues', self.cues), ('close', self.closes),
                   *([('without a desk', self.desk), ('close', self.closes)] if (self.folder / 'proben' / 'pult.fuga').exists() else [])]
                  if (self.folder / 'proben').exists() else []),
                *([of for name in EXAMPLES for of in ((name, lambda name=name: self.example(name)), ('close', self.closes))]
                  if (self.folder / 'beispiel-shows').exists() else []),
                *([('by itself', self.alone), ('close', self.closes)] if 'SHOW_ALONE' in os.environ else [])]

    def finds(self):
        """The line of the show on the first page: what one clicks before is some other program."""
        down = 60
        others = []
        while True:
            left, top, _, height = desktop.inside(self.window)
            holds(down < height - 40, f'no click opens it, only {others}')
            desktop.click(left + 80, top + down)
            self.soon(lambda: self.title() != 'Fugator', 1.5)
            down += 14
            if self.title() == self.program.name:
                break
            if self.title() != 'Fugator':
                if self.title() not in others:
                    others.append(self.title())
                self.starts()
                self.waits(lambda: self.title() == 'Fugator', 'no first page')
        self.runs()
        time.sleep(3)
        self.shot('n2-waits')
        return f'click at {down}; above it stand {others}'

    def begins(self):
        self.starts(self.program, '--record', self.record)
        self.waits(lambda: self.title() == self.program.name, 'it does not open')
        self.runs()
        self.fine()
        left, top, width, height = desktop.inside(self.window)
        desktop.click(left + width * 3 // 4, top + height // 4)
        return 'it runs'

    def fine(self):
        """No red line below."""
        holds(not self.red(), 'a red line stands below')
        return True

    def lines(self, green):
        """How many points below the areas have about this colour: red with so much green."""
        left, top, width, height = desktop.inside(self.window)
        bits = desktop.Shot(left, top + height * 2 // 3, width, height // 3).bits
        return sum(bits[i + 2] > 200 and abs(bits[i + 1] - green) < 40 and bits[i] < 60 for i in range(0, len(bits), 4))

    def red(self):
        return self.lines(0) > 20

    def key(self, name, code, seconds=90):
        """Presses it, and waits until the program has heard it; the tick of that."""
        before = len(self.recorded())
        desktop.press(code)
        line = self.waits(lambda: next((of for of in self.recorded()[before:] if 'pressed' in of or 'tasten' in of or '(key :' in of), None),
                          f'the program does not hear {name}', seconds)
        return line

    def tick(self):
        ticks = [int(m[1]) for m in (re.match(r';; @ (\d+)', of) for of in self.recorded()) if m]
        return ticks[-1] if ticks else 0

    def space(self):
        line = self.key('space', 0x20)
        began, first = time.time(), self.tick()
        time.sleep(20)
        self.key('t', ord('T'))
        self.shot('n3-title')
        self.fine()
        self.pace = (self.tick() - first) / (time.time() - began)
        return f'{line!r}; {self.pace:.1f} ticks a second'

    def keys(self):
        for digit, name in [('2', 'aurora'), ('3', 'storm'), ('4', 'whale'), ('5', 'morning')]:
            self.key(digit, ord(digit))
            # Ten seconds of the show, or what this computer makes of them in a while.
            time.sleep(min(60, max(8, 60 * 10 / max(self.pace, 1))))
            self.shot(f'n4-{digit}-{name}')
            self.fine()
        return '2 to 5'

    def flash(self):
        begin = time.time()
        self.key('b', ord('B'))
        self.waits(lambda: any(of[18] > 60 for of in self.lamps.since(begin)), 'channel 19 does not flash', 60)
        return f'channel 19 goes to {max(of[18] for of in self.lamps.since(begin))}'

    def lights(self):
        heard = self.lamps.heard
        holds(heard, 'nothing comes')
        kinds = len({of for _, of in heard})
        holds(kinds > 10, 'the lamps stand still')
        seconds = heard[-1][0] - heard[0][0]
        return f'{len(heard)} packets in {seconds:.0f} s, {kinds} different, last {heard[-1][1]}'

    def phone(self):
        self.key('0', ord('0'))
        before = len(self.recorded())
        for i in range(5):
            osc('/ort', 0.2 * i, 0.4)
            time.sleep(0.3)
        line = self.waits(lambda: next((of for of in self.recorded()[before:] if 'ort' in of), None), 'no place comes', 60)
        time.sleep(1)
        self.shot('n5-drops')
        osc('/los')
        self.waits(lambda: next((of for of in self.recorded()[before:] if ' los' in of), None), 'no start comes', 60)
        return repr(line)

    def art_net(self):
        """The lamps go to a box that takes Art-Net: to its address first, and then to whoever answers."""
        try:
            box = self.box = Box()
        except OSError as why:
            return f'not tried: no box beside the program here, {why}'
        file = self.program.with_name('2-geraete.fuga')
        text = file.read_text(encoding='utf-8')
        own = re.search(r'\(DmxOut\s+(\S+)\s+:protocol :art-net :universe 0', text)
        name = own[1] if own else 'lampen'
        old = own[0] if own else re.search(r'\(DmxOut\s+lampen\s+:universe 1', text)[0]
        said = []
        try:
            # Under Wine only one of a computer can listen at the port.
            for more in (f' :address "{box.HERE}"', '')[:1 if 'SHOW_WINE' in os.environ else 2]:
                before, begin = self.swaps(), time.time()
                file.write_text(text.replace(old, f'(DmxOut {name} :protocol :art-net :universe 0{more}'), encoding='utf-8')
                self.waits(lambda: self.swaps() > before, 'it does not take the new address', 60)
                if not more:
                    time.sleep(5)
                    said.append(f'{len(box.questions)} questions before')
                    try:
                        said.append(f'listens at {box.hears_questions()}')
                    except OSError as why:
                        said.append(f'cannot hear the questions: {why}')
                    self.shot('n5b-nobody-answers')
                    begin, asked = time.time(), [0]

                def light():
                    # A box answers each question; here it answers every second, as it may not hear them.
                    if not more and time.time() > asked[0] + 1:
                        asked[0] = time.time()
                        box.answers()
                    return len({of for _, of in box.since(begin)}) > 3
                self.waits(light, f'no light comes{more}', 60)
                universes = {of for of, _ in box.since(begin)}
                holds(universes == {0}, universes)
                said.append(f'{len(box.since(begin))} packets{more}, last {box.heard[-1][2]}')
                if own:
                    # The other device gives the same light as sACN.
                    came, sacn = {of for _, of in box.since(begin)}, set(self.lamps.since(begin - 5))
                    said.append(f'{len(came & sacn)} of {len(came)} different ones came over sACN, too')
                    holds(len(came & sacn) > len(came) / 2, said)
                self.shot('n5a-art-net-address' if more else 'n5c-who-answers')
            said.append(f'{len(box.questions)} questions, the last from {box.questions[-1][1] if box.questions else None}')
        finally:
            before = self.swaps()
            file.write_text(text, encoding='utf-8')
        self.waits(lambda: self.swaps() > before or own and file.read_text(encoding='utf-8') == text, 'it does not go back', 60)
        self.fine()
        return '; '.join(said)

    def free(self):
        self.key('f', ord('F'))
        self.key('4', ord('4'))
        time.sleep(min(60, max(5, 60 * 5 / max(self.pace, 1))))
        self.shot('n6-free')
        self.fine()
        return 'sky 4'

    def swaps(self):
        return sum(of.startswith(';; === swap') for of in self.recorded())

    def changed(self):
        file = self.program.with_name('4-bild.fuga')
        text = file.read_text(encoding='utf-8')
        holds('-0.42' in text, 'there is no moon in the file')
        before, began = self.swaps(), time.time()
        file.write_text(text.replace('-0.42', '0.42'), encoding='utf-8')
        self.waits(lambda: self.swaps() > before, 'it goes on as the old one', 60)
        took = time.time() - began
        time.sleep(4)
        self.fine()
        self.runs()
        self.shot('n7-moon-right')
        return f'the new one after {took:.1f} s'

    def wrong(self):
        file = self.program.with_name('5-licht.fuga')
        text = file.read_text(encoding='utf-8')
        orange = self.lines(143)
        try:
            file.write_text(text.replace('(rgb 0.05 0.75 0.40)', '(rgb 0.05 0.75 grün)'), encoding='utf-8')
            self.waits(lambda: self.lines(143) > orange + 200, 'no line says so', 60)
            self.runs()
            self.shot('n8-wrong')
            before = self.swaps()
        finally:
            file.write_text(text.replace('(rgb 0.05 0.75 0.40)', '(rgb 0.75 0.05 0.40)'), encoding='utf-8')
        self.waits(lambda: self.swaps() > before, 'it does not take the right one', 60)
        self.waits(lambda: self.lines(143) < orange + 100, 'the line stays', 60)
        return 'the old one goes on, an orange line comes and goes'

    def its_cues(self):
        """Free play goes on from before: night, northern lights, storm, and lightning once that is there."""
        self.key('1', ord('1'))
        time.sleep(6)
        self.shot('n8a-night')
        self.key('n', ord('N'))
        time.sleep(6)
        self.shot('n8b-lights')
        begin = time.time()
        self.key('n', ord('N'))
        # A computer without a graphics card shows every tick, only later: six seconds of the show may take ten minutes.
        is_slow = self.pace < 5
        if not is_slow:
            self.waits(lambda: any(of[18] > 60 for of in self.lamps.since(begin)), 'no lightning comes with the storm', 200)
        took = 'too slow here to wait for the lightning' if is_slow else f'lightning {time.time() - begin:.1f} s after the key'
        self.shot('n8c-storm')
        self.fine()
        file = self.program.with_name('3-ablauf.fuga')
        text = file.read_text(encoding='utf-8')
        new = re.sub(r'(\(Preset sturm .*seegang) 1\.00', r'\1 0.40', text)
        holds(new != text, 'there is no preset of the storm')
        before = self.swaps()
        file.write_text(new, encoding='utf-8')
        self.waits(lambda: self.swaps() > before, 'it does not take the calmer storm', 60)
        time.sleep(4)
        self.shot('n8d-calmer')
        self.fine()
        return f'{took}; the calmer storm is taken'

    def its_panic(self):
        holds(not self.is_black(), 'it is black too early')
        self.key('x', ord('X'))
        self.waits(self.is_black, 'x does not make it black', 60)
        begin = time.time()
        self.waits(lambda: len(self.lamps.since(begin)) > 5, 'the lamps end', 30)
        self.shot('n8e-panic')
        self.key('x', ord('X'))
        self.waits(lambda: not self.is_black(), 'it stays black', 60)
        self.fine()
        return 'black, the lamps go on, and back'

    def waiting(self):
        desktop.to_the_front(self.window)
        left, top, width, height = desktop.inside(self.window)
        desktop.click(left + width * 3 // 4, top + height // 4)
        self.key('space', 0x20)
        time.sleep(min(90, max(8, 60 * 7 / max(self.pace, 1))))
        self.key('0', ord('0'))
        file = self.waits(lambda: next(self.folder.rglob('abende.csv'), None), 'no abende.csv comes', 60)
        time.sleep(3)
        self.shot('n9-end')
        self.fine()
        return f'{file.relative_to(self.folder)}: {file.read_text(encoding="utf-8")!r}'

    def large(self):
        self.starts(self.program, '--size', '1920x1080')
        self.waits(lambda: self.title() == self.program.name, 'it does not open')
        self.runs()
        time.sleep(5)
        self.shot('n10-full-hd')
        self.fine()
        return 'it runs'


    def plays_a_trial(self, name, of='proben', moves=True):
        self.record = self.folder / f'{name}-abend.fuga'
        program = self.folder / of / f'{name}.fuga'
        self.starts(program, '--record', self.record)
        self.waits(lambda: self.title() == program.name, 'it does not open')
        # A board stands still until something comes.
        if moves:
            self.runs()
        left, top, width, height = desktop.inside(self.window)
        desktop.click(left + width * 3 // 4, top + height // 4)
        self.fine()

    def camera(self):
        self.plays_a_trial('kamera')
        time.sleep(4)
        self.shot('p1-no-camera')
        self.fine()
        return [of for of in self.recorded() if of.startswith(';; @') and 'kamera' in of][:4]

    def is_black(self):
        left, top, width, height = desktop.inside(self.window)
        bits = desktop.Shot(left + width * 11 // 16, top + height // 5, width // 8, height // 6).bits
        return max(max(bits[i:i + 3]) for i in range(0, len(bits), 4)) < 12

    def cues(self):
        self.plays_a_trial('cues')
        heard = []
        for name, code, seconds in [('space', 0x20, 3), ('3', ord('3'), 4), ('space', 0x20, 10)]:
            heard.append(self.key(name, code))
            time.sleep(seconds)
            self.shot(f'p2-cue-{len(heard)}')
            self.fine()
        holds(not self.is_black(), 'it is black too early')
        heard.append(self.key('escape', 0x1B))
        self.waits(self.is_black, 'panic does not make it black', 30)
        time.sleep(1)
        self.shot('p3-panic')
        heard.append(self.key('escape', 0x1B))
        self.waits(lambda: not self.is_black(), 'it stays black', 30)
        self.runs()
        self.shot('p4-back')
        return heard

    def example(self, name):
        """One of the four shows for his devices: what it shows, each key it knows, and black and back."""
        box = None
        if name.startswith('1') and 'SHOW_WINE' not in os.environ:
            try:
                box = self.box = getattr(self, 'box', None) or Box()
            except OSError as why:
                print('no box beside the program:', why)
        begin = time.time()
        self.plays_a_trial(name, 'beispiel-shows', not name.startswith('1'))
        time.sleep(6)
        self.shot(f'e{name[0]}-0')
        said, first = [], self.tick()
        if box:
            for _ in range(8):
                box.answers()
                time.sleep(1)
            said.append(f'the box hears {len(box.heard)} packets, last {box.heard[-1][1:] if box.heard else None}')
        for key, code in EXAMPLES[name]:
            self.key(key, code)
            for _ in range(5):
                if box:
                    box.answers()
                time.sleep(1)
            self.shot(f'e{name[0]}-{key}')
            self.fine()
            if box:
                holds(box.since(begin), 'the box hears nothing')
                lit = [i + 1 for i, level in enumerate(box.heard[-1][2]) if level]
                said.append(f'{key}: universe {box.heard[-1][1]}, channels {lit}')
        if not name.startswith('1'):
            holds(not self.is_black(), 'it is black too early')
            self.key('x', ord('X'))
            self.waits(self.is_black, 'x does not make it black', 60)
            self.key('x', ord('X'))
            self.waits(lambda: not self.is_black(), 'it stays black', 60)
        if not name.startswith('1'):
            self.runs()
        said.append(f'{(self.tick() - first) / (time.time() - begin):.1f} ticks a second')
        said += [of for of in self.recorded() if of.startswith(';; @ 0')][:6]
        return said

    def desk(self):
        self.plays_a_trial('pult')
        time.sleep(4)
        self.shot('p5-no-desk')
        self.fine()
        return [of for of in self.recorded() if of.startswith(';; @')][:4]

    def alone(self):
        """Nobody is there: small, so that a computer without a graphics card keeps up with the clock."""
        file, log = self.program.with_name('2-geraete.fuga'), self.program.with_name('abende.csv')
        text = file.read_text(encoding='utf-8')
        new = re.sub(r'(\(Control von-selbst\s+:default) false', r'\1 true', text)
        holds(new != text, 'there is no von-selbst')
        file.write_text(new, encoding='utf-8')

        def evenings():
            return log.read_text(encoding='utf-8').splitlines()[1:] if log.exists() else []
        before, began = len(evenings()), time.time()
        self.starts(self.program, '--size', '320x180')
        self.waits(lambda: self.title() == self.program.name, 'it does not open')
        self.waits(lambda: len(evenings()) > before, 'no evening comes to its end', 540)
        took = time.time() - began
        self.shot('n11-alone')
        self.fine()
        return f'{evenings()[-1]!r} after {took:.0f} s'


def main():
    _, _, fugator, nachtmeer, pictures, *more = sys.argv
    with tempfile.TemporaryDirectory(prefix='Fugator für ', ignore_cleanup_errors=True) as folder:
        zipfile.ZipFile(fugator).extractall(folder)
        folder = pathlib.Path(folder, 'Fugator')
        for of in (nachtmeer, *more):
            zipfile.ZipFile(of).extractall(folder)
        print((folder / 'LIESMICH.txt').read_text(encoding='utf-8').splitlines()[1])
        show = Show(folder, pathlib.Path(pictures), Lamps())
        passed = []
        for name, step in show.steps():
            passed.append(trial.tried(name, step))
            if not passed[-1]:
                show.shot(f'failed-{len(passed)}')
            if not passed[-1] and show.process is None:
                break
        show.ends()
        print('===== the recording')
        if show.record.exists():
            lines = show.record.read_text(encoding='utf-8').splitlines()
            print('\n'.join([of[:160] for of in lines if of.startswith(';; @')][:120]))
        print('Result:', 'ok' if all(passed) else 'failed')
        return not all(passed)


if __name__ == '__main__':
    sys.exit(main())
