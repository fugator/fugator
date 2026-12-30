"""Tries the zip of pack.py on Windows, as someone would who only has the zip.

    python engine/package/trial.py ZIP [--pictures FOLDER]
    python engine/package/trial.py ZIP --defects

unpacks it into a new folder with a space and an umlaut in its name and looks at five things: whether a licence stands
there for each crate; whether each program asks only for libraries that a bare Windows has; whether both commands
compute every program of the folder; whether the window opens as at a double click, shows a program, takes a fader, a
node of the graph, a saved file, F11 and a closed window, and shows a film; and whether one is told where there is no
such file, and where there is no window. With --pictures it writes what the screen showed. With --defects it builds
defects into the folder and fails unless each is noticed. The last line is `Result: ok` or `Result: failed`.

It takes the mouse and the screen for a minute, so it is made for a computer that nobody uses, such as those of GitHub.
Python 3.11 or newer, standard library only.
"""
import argparse
import json
import os
import pathlib
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import zipfile

import desktop

WINDOWS = pathlib.Path(os.environ.get('SystemRoot', 'C:/Windows'))
# What some program brought to the computer, as the tools of GitHub do; a bare Windows does not have it.
BROUGHT = ('vcruntime', 'msvcp', 'msvcr1', 'concrt', 'vcomp', 'mfc', 'libgcc', 'libstdc', 'libwinpthread')
CONSOLES = ('ConsoleWindowClass', 'CASCADIA_HOSTING_WINDOW_CLASS')
SCREEN = (1920, 1080)
F11 = 0x7A


class Failed(Exception):
    pass


def holds(what, says):
    if not what:
        raise Failed(says)


def main():
    args = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    args.add_argument('zip', type=pathlib.Path)
    args.add_argument('--pictures', type=pathlib.Path)
    args.add_argument('--defects', action='store_true')
    args = args.parse_args()
    with tempfile.TemporaryDirectory(prefix='Fugator für ', ignore_cleanup_errors=True) as folder:
        with zipfile.ZipFile(args.zip) as zipped:
            zipped.extractall(folder)
        folder = pathlib.Path(folder, 'Fugator')
        if args.defects:
            passed = defects(folder)
        else:
            trial = Window(folder, args.pictures)
            steps = [('licences', lambda: licences(folder)), ('libraries', lambda: libraries(folder)),
                     ('commands', lambda: commands(folder)), *trial.steps()]
            passed = [tried(name, step) for name, step in steps]
    print('Result:', 'ok' if all(passed) else 'failed')
    return not all(passed)


def tried(name, step):
    began = time.time()
    try:
        says = step()
    except Failed as why:
        print(f'FAILED  {name}: {why}', flush=True)
        return False
    print(f'ok      {name}: {says} ({time.time() - began:.0f} s)', flush=True)
    return True


def licences(folder):
    """The crates that LIZENZEN.txt lists, and whose text stands below."""
    file = folder / 'LIZENZEN.txt'
    holds(file.exists(), f'there is no {file.name}')
    listed, *below = re.split(r'^=+\n(.*)\n=+$', file.read_text(encoding='utf-8'), flags=re.M)
    crates = re.findall(r'^(\S+ \d\S*): ', listed, flags=re.M)
    holds(crates, f'{file.name} lists no crate')
    there = {name for names, text in zip(below[::2], below[1::2]) if text.strip() for name in names.split(', ')}
    for crate in crates:
        holds(crate in there, f'no licence stands there for {crate}')
    return f'{len(crates)} crates'


def libraries(folder):
    """What each program asks Windows for when it starts."""
    programs = sorted(folder.rglob('*.exe'))
    holds(len(programs) == 3, f'{len(programs)} programs instead of 3')
    asked = {name.lower() for program in programs for name in imports(program.read_bytes())}
    for name in sorted(asked):
        holds(not name.startswith(BROUGHT), f'{name} is no part of a bare Windows')
        # What begins so stands for a part of Windows and is no file everywhere.
        is_there = name.startswith(('api-ms-win-', 'ext-ms-')) or (WINDOWS / 'System32' / name).exists()
        holds(is_there, f'{name} is not there')
    return f'{len(asked)}, all of Windows'


def imports(program):
    """The names of the libraries in the tables of imports of a program for Windows, the delayed ones too."""
    head, = struct.unpack_from('<I', program, 0x3C)
    sections, optional = struct.unpack_from('<H12xH', program, head + 6)
    directories = head + 24 + {0x20B: 112, 0x10B: 96}[struct.unpack_from('<H', program, head + 24)[0]]
    parts = [struct.unpack_from('<IIII', program, head + 24 + optional + 40 * i + 8) for i in range(sections)]

    def at(address):
        for size, begins, raw, place in parts:
            if begins <= address < begins + max(size, raw):
                return address - begins + place
        raise Failed('this program is broken')
    for directory, step, name in [(1, 20, 12), (13, 32, 4)]:
        table, size = struct.unpack_from('<II', program, directories + 8 * directory)
        entry = at(table) if size else None
        while entry is not None and (address := struct.unpack_from('<I', program, entry + name)[0]):
            begins = at(address)
            yield program[begins:program.index(b'\0', begins)].decode()
            entry += step


# Simulations that are too much for the processor alone, which says so and stops.
FOR_A_CARD = ('sim-physics', 'sim-softbody')


def commands(folder, ticks=30):
    """Every program of the folder, computed by both commands."""
    programs = sorted(folder.glob('beispiele*/*.fuga'))
    holds({program.parent.name for program in programs} == {'beispiele', 'beispiele-nodes'}, 'programs are missing')
    for command in ('fugator', 'fugator-gpu'):
        for program in programs:
            if command == 'fugator' and program.stem in FOR_A_CARD:
                continue
            whose = f'{command} {program.name}'
            pictures = folder / 'bilder' / command / program.stem
            call = [folder / 'befehle' / f'{command}.exe', 'run', program, '--size', '320x180', '--ticks', str(ticks),
                    '--json', '--pictures', pictures]
            try:
                done = subprocess.run(call, cwd=folder, env=bare(), capture_output=True, text=True, encoding='utf-8',
                                      timeout=120)
            except subprocess.TimeoutExpired:
                raise Failed(f'{whose} is not done after two minutes') from None
            answer = json.loads(done.stdout or '{}')
            holds('stops' not in answer, f'{whose} stops: {answer.get("stops")}')
            errors = [of for of in answer.get('findings', []) if of['error']]
            holds(not errors, f'{whose} finds {errors}')
            holds(done.returncode == 0, f'{whose} ends with {done.returncode}: {done.stderr.strip()}')
            written = len(list(pictures.glob('*.png')))
            holds(written == ticks, f'{whose} gives {written} pictures instead of {ticks}')
    return f'{len(programs)} programs, each with both, but {len(FOR_A_CARD)} only on the GPU'


def bare():
    """The environment without the paths to what else lies on this computer."""
    path = os.pathsep.join([str(WINDOWS / 'System32'), str(WINDOWS)])
    return {name: value for name, value in os.environ.items() if name.upper() != 'PATH'} | {'PATH': path}


class Window:
    """The window, opened and used as someone does. Each step begins where the one before has left it."""

    def __init__(self, folder, pictures=None):
        self.folder, self.pictures = folder, pictures
        self.program = folder / 'beispiele' / '1-ringe.fuga'
        self.process = self.window = None

    def steps(self):
        return [('double click', self.opens), ('a program of the first page', self.chooses), ('close', self.closes),
                ('a program that is given to it', self.is_given), ('a fader', self.moves),
                ('a node of the graph', self.puts), ('a saved file', self.saves), ('F11', self.fills),
                ('close with a recording', self.closes), ('a film', self.plays),
                ('a file that is not there', self.says), ('no window', self.fails)]

    def starts(self, *parameters):
        self.ends()
        self.before = {of.handle for of in desktop.windows()}
        os.environ['PATH'] = bare()['PATH']
        self.process = desktop.open_as_a_click(self.folder / 'Fugator.exe', *parameters)
        self.window = self.waits(lambda: next(self.its_windows(), None), 'no window comes', 60)

    def its_windows(self):
        for of in desktop.windows(self.process):
            left, top, right, bottom = of.place
            if of.kind not in CONSOLES and right - left > 200 and bottom - top > 200:
                yield of

    def waits(self, until, says, seconds=20):
        """What `until` gives as soon as that is something; it fails where the window ends before."""
        end = time.time() + seconds
        while time.time() < end:
            if found := until():
                return found
            if self.process is None:
                time.sleep(0.1)
                continue
            code = desktop.ended(self.process, 0.1)
            holds(code is None, f'{says}: it has ended with {code}')
        self.shot('failed')
        raise Failed(f'{says} within {seconds} s')

    def soon(self, until, seconds=3):
        """What `until` gives, but no later than this. What the mouse does counts in the next picture that the window
        draws, and of all it does before that only the last: a computer that draws slowly needs a break after each."""
        end = time.time() + seconds
        while not (found := until()) and time.time() < end:
            time.sleep(0.05)
        return found

    def title(self):
        now = next(self.its_windows(), None)
        return now.title if now else ''

    def shot(self, name):
        if self.pictures:
            self.pictures.mkdir(parents=True, exist_ok=True)
            (self.pictures / f'{name}.png').write_bytes(desktop.Shot(0, 0, *desktop.screen()).png())

    def runs(self):
        """Whether something moves where the picture is."""
        left, top, width, height = desktop.inside(self.window)
        # In the upper part of the right half; the graph fills the left one.
        area = left + width * 5 // 8, top + height // 5, width // 4, height // 4
        last, changes = desktop.Shot(*area), 0

        def moves():
            """Whether it has changed five times; that a picture comes at all changes it only once or twice."""
            nonlocal last, changes
            now = desktop.Shot(*area)
            changes += last.differs(now)
            last = now
            return changes >= 5
        # A picture of the film stands for two ticks, and the slower ones of the computers at GitHub, which have no
        # graphics card, may need more than 20 seconds for so many.
        self.waits(moves, 'nothing moves in the picture', 60)

    def opens(self):
        desktop.sized(*SCREEN)
        self.starts()
        self.waits(lambda: self.title() == 'Fugator', 'it does not begin with its first page')
        time.sleep(1)
        # A console of Windows counts as a window of the program in it, one of the Terminal as its own.
        consoles = [of for of in desktop.windows() if of.kind in CONSOLES and of.handle not in self.before]
        holds(not consoles, f'beside it opens {consoles}')
        self.shot('1-first-page')
        return 'the first page is there, and no console'

    def chooses(self):
        left, top, _, height = desktop.inside(self.window)
        # Where the first program stands is for the page to say; it is the topmost thing that takes a click.
        for down in range(60, height, 14):
            desktop.click(left + 80, top + down)
            if self.soon(lambda: self.title() != 'Fugator'):
                break
        holds(self.title() == self.program.name, f'the click opens {self.title()!r}, not {self.program.name}')
        self.runs()
        self.shot('2-program')
        return f'{self.title()} runs'

    def is_given(self):
        self.record = self.folder / 'abend.fuga'
        self.starts(self.program, '--record', self.record)
        self.waits(lambda: self.title() == self.program.name, 'it does not open the program')
        self.runs()
        return 'it runs'

    def moves(self):
        left, top, width, height = desktop.inside(self.window)

        def line_of_a_fader():
            lines = self.recorded()
            return next((line for line in lines if line.startswith(';; @') and len(line.split()) == 5), None)
        # Below the picture, whose area ends at three fifths, and below the tabs there.
        for down in range(height * 3 // 5 + 30, height - 40, 9):
            desktop.drag(left + width - 240, top + down, left + width - 110, top + down)
            if self.soon(line_of_a_fader):
                break
        line = self.waits(line_of_a_fader, 'no line of a fader comes', 5)
        self.shot('3-fader')
        return f'it writes {line!r}'

    def puts(self):
        """Where one puts a node stands in a file beside the program."""
        left, top, width, height = desktop.inside(self.window)
        places = self.program.with_suffix('.layout.json')
        # The graph fills the left half, below its tab. Beside a node the mouse drags all of it, and it goes on.
        for down in range(60, height * 3 // 4, 14):
            desktop.drag(left + width // 4, top + down, left + width // 4 + 70, top + down + 20)
            if self.soon(places.exists):
                break
        self.waits(places.exists, 'no file with places comes', 5)
        moved = self.waits(lambda: moved_in(places), 'no node has a place in it', 5)
        self.shot('3-node')
        return f'{places.name} keeps the place of {moved!r}'

    def recorded(self):
        text = self.record.read_text(encoding='utf-8') if self.record.exists() else ''
        return text.splitlines()

    def saves(self):
        text = self.program.read_text(encoding='utf-8')
        # Another first line would do as well; so one sees it.
        self.program.write_text(text.replace('0.5625', '1.5'), encoding='utf-8')
        self.waits(lambda: any(line.startswith(';; === swap') for line in self.recorded()), 'it goes on as the old one')
        self.runs()
        self.shot('4-saved')
        self.program.write_text(text, encoding='utf-8')
        return 'the program goes on as the new one'

    def fills(self):
        whole = (0, 0, *desktop.screen())
        desktop.to_the_front(self.window)
        for name, is_there in [('fill', lambda place: place == whole), ('leave', lambda place: place != whole)]:
            desktop.press(F11)
            self.waits(lambda: is_there(desktop.inside(self.window)), f'it does not {name} the screen')
            time.sleep(1)
            self.shot(f'5-{name}')
        return 'it fills the screen, and leaves it again'

    def closes(self):
        desktop.close(self.window)
        code = desktop.ended(self.process, 20)
        holds(code == 0, 'it is still there' if code is None else f'it ends with {code}')
        self.process = None
        return 'it ends with 0'

    def plays(self):
        film = self.folder / 'beispiele' / '6-film.fuga'
        self.starts(film)
        self.waits(lambda: self.title() == film.name, 'it does not open the program')
        self.runs()
        self.shot('6-film')
        self.closes()
        # The water moves also where the film stands still. Without it only the film does.
        text = film.read_text(encoding='utf-8')
        still = re.sub(r'(\(Control wasser +:default) \S+', r'\1 0.0', text)
        holds(still != text, 'there is no water in the program')
        film.write_text(still, encoding='utf-8')
        self.starts(film)
        self.runs()
        self.closes()
        film.write_text(text, encoding='utf-8')
        return 'it runs, also without the water'

    def says(self):
        """No program, and nobody who reads standard error: the window has to say it, and to stay."""
        self.starts(self.folder / 'fehlt.fuga')
        self.waits(lambda: self.title() == 'Fugator', 'the first page does not come')
        time.sleep(1)
        self.shot('7-not-there')
        self.closes()
        return 'the first page comes, and stays'

    def fails(self):
        """Where no window opens, here because of a wrong call, the editor says why."""
        before = {of.handle for of in desktop.windows()}
        code = desktop.ended(desktop.open_as_a_click(self.folder / 'Fugator.exe', '--wrong'), 20)
        holds(code == 2, f'it ends with {code}, not with 2')

        def editor():
            new = [of for of in desktop.windows() if of.handle not in before]
            return next((of for of in new if 'fugator-window' in of.title), None)
        there = self.waits(editor, 'no editor opens')
        time.sleep(1)
        self.shot('8-editor')
        desktop.close(there)
        return f'the editor opens {there.title!r}'

    def ends(self):
        if self.process is not None:
            desktop.end(self.process)
            self.process = None


def moved_in(places):
    """The first node that someone has moved, as the file calls it; none while another file takes its place."""
    try:
        return next(iter(json.loads(places.read_text(encoding='utf-8'))['moved']), None)
    except (OSError, ValueError):
        return None


def defects(folder):
    """Each defect has to be noticed by the step that is there for it."""
    def notices(name, step):
        try:
            step()
        except Failed as why:
            print(f'ok      {name}: {why}', flush=True)
            return True
        print(f'FAILED  {name}: nobody notices', flush=True)
        return False
    passed = []
    text = folder / 'LIZENZEN.txt'
    whole = text.read_text(encoding='utf-8')
    text.write_text(whole[:whole.index('\n====')], encoding='utf-8')
    passed.append(notices('licences that are missing', lambda: licences(folder)))
    text.write_text(whole, encoding='utf-8')
    extra = folder / 'befehle' / 'fugator.exe'
    kept = extra.read_bytes()
    # Python itself is a program that asks for the runtime of Visual C++.
    shutil.copyfile(sys.executable, extra)
    passed.append(notices('a library that a bare Windows lacks', lambda: libraries(folder)))
    extra.write_bytes(kept)
    for name, text in [('an error', '(+ 1 true)'), ('no picture', '(+ 1 2)'),
                       ('a name that is not there', '(generate (rel 1.0) (fn [p] hel))')]:
        broken = folder / 'beispiele' / '0-defect.fuga'
        broken.write_text(text, encoding='utf-8')
        passed.append(notices(f'a program with {name}', lambda: commands(folder)))
        broken.unlink()
    window = Window(folder)
    window.program.write_text('(generate (rel 1.0) (fn [p] 0.5))', encoding='utf-8')
    window.opens()
    passed.append(notices('a picture that stands still', window.chooses))
    window.ends()
    film = folder / 'beispiele' / '6-film.fuga'
    text = film.read_text(encoding='utf-8')
    film.write_text(text.replace('(texture film t)', '(texture film (seconds 0.0))'), encoding='utf-8')
    passed.append(notices('a film that stands still', window.plays))
    window.ends()
    film.write_text(text, encoding='utf-8')
    film.with_suffix('.mp4').unlink()
    passed.append(notices('a film that is not there', window.plays))
    window.ends()
    program = bytearray((folder / 'Fugator.exe').read_bytes())
    # What Windows opens for it stands in its head: 2 is a window, 3 a console.
    place = struct.unpack_from('<I', program, 0x3C)[0] + 24 + 68
    holds(program[place] == 2, 'Fugator.exe is no program with a window')
    program[place] = 3
    (folder / 'Fugator.exe').write_bytes(program)
    passed.append(notices('a console beside the window', window.opens))
    window.ends()
    return passed


if __name__ == '__main__':
    sys.exit(main())
