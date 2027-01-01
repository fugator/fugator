"""model.py: what the model says to every program the engine is compared on.

    python engine/conformance/model.py CHECKOUT [SOURCE ...] [--part PART] [--seed SEED] [--rounds N] [--with WORD] > verdicts.jsonl

CHECKOUT is a checkout of this repository at the commit engine/spec-commit names (ADR-0054 sentence 8). The
script loads the model of that checkout and asks it about every program of ADR-0054 sentence 1: every example in
Fuga with attributes that `check` runs, every small program of model/drivers/small.py and every file of the corpus
as model/drivers/korpus.py reads it, with the modules it reaches, as one block. Beside them it asks about programs
that are broken: damaged copies of the examples and of the corpus (damage.py), and the programs of kept.jsonl, each kept
because a fault of the model or of the engine showed at it, or would show nowhere else. At last it asks what a File
reads from the contents in files.jsonl and from damaged copies of them, what the host does with the voices of the
programs in voices.py, and what is unfinished in each program of the other sources that may lack something. SOURCE limits
it to some of them: kept, examples, small, korpus, damaged, files, voices, unfinished. --seed and --rounds draw other and
more damaged copies and voices, for a hunt by hand, and --with leaves only the programs that hold WORD; the comparison is
the one without them. --part kept asks about the sources that pull requests for the engine add programs to, which takes
minutes, and --part most about all others; each says what is unfinished in its own programs, and the two together are the
whole, so that the answers can be kept apart (.github/actions/answers/).

It writes one JSON array per program, in a fixed order:

    [source, case, program or null, ticks, size, verdict]

where program is null when it is the case itself; for files the case is what stands in the file, each byte as the
character with its number. size is [width, height] where an example names one, [] for an example that names none and
null for a program of a driver and for files (the model tells these apart, RASTER-17); a damaged copy has the ticks
and the size of its program, a kept program those of an example that names none. The verdict is one of

    ["values", findings, values]             the model gives values; where size is not null, there is a
    ["values", findings, values, effects]    fourth entry, the effects of each tick
    ["error", findings]                      the checker reports an error, or a content cannot be read (UNREADABLE)
    ["open", question, findings]             the model is not determined: it stops at a box or an open question
    ["refused", line, why, findings]         the model says that this line of the script is none (SRC-06, SRC-33), or none
                                             between versions (ADR-0076); the findings are those of the program without it
    ["crash", text]                          the model itself failed on the program; the text begins with the
                                             error and the function it came from, "KeyError in f: ..."
    ["left out", why]                        nothing is compared, below

findings is a list of [code, line], values a list of what the model shows of the value of each tick, effects a
list per tick of what it shows of each effect. Values and effects are shown as the model shows them (show_value,
show_effect); a Float so shown reads back to the same 32 bits. The small programs and the corpus show no effects
(ADR-0057, "Folgen"), so for them none are compared. For voices the value of a tick is a text with one entry for each
voice at the output: its name, what the host does with it, and at which place in it, in units of show time. For
unfinished there are no ticks, and the values are texts, one for each thing that `check` lists as unfinished (HOLE-02):
its line and what it says of it.

A damaged copy can make a size so large that the model does not come to an end; no rule bounds sizes. A copy the
model needs more than LIMIT seconds for, or more memory than there is, is left out, and the comparison counts it.
So is a program of any source at which the stack of Python ends before the 1000 calls inside one another that PURE-59
allows (box `depth` in 53-purity): what it gives is determined, but the model does not get there, and one Python gets
further than another.

Nothing here judges: the script only asks the model, the way spec.py verdicts and the drivers do, and keeps the
line of each finding, which spec.py verdicts leaves out. A file of the corpus is asked as the program its block
writes, with every finding at its line in that block; korpus.py then counts a finding of a reached file for the
file it reads (ADR-0075), which is how that driver reports, not what the model says to the program. It runs the
programs on all cores, each share in a process of its own.
"""
import json
import multiprocessing
import os
import re
import runpy
import signal
import sys
import traceback
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import damage
import voices

PROGRAMS = ('kept', 'examples', 'small', 'korpus', 'damaged')
SOURCES = (*PROGRAMS, 'files', 'voices', 'unfinished')
GROWS = ('kept', 'voices')      # the sources that grow with the engine
PARTS = {'kept': (*GROWS, 'unfinished'), 'most': tuple(source for source in SOURCES if source not in GROWS), '': SOURCES}
MAY_LACK = re.compile(r'(?<![^\s()\[\]{}])(_|match|xfade)(?![^\s()\[\]{}])')    # a hole, or a form that may lack a case
KEPT = Path(__file__).with_name('kept.jsonl')
FILES = Path(__file__).with_name('files.jsonl')
REASON = re.compile(r'(:text "[^"\\]*), Zeile ([0-9]+): (?:[^"\\]|\\.)*"')   # an Error says why a part of a file is not to be read
REFUSED = re.compile(r'Zeile ([0-9]+): (.*)', re.DOTALL)     # what a ValueError says where the model refuses a line of a script (SRC-06)
UNREADABLE = 'E-UNREADABLE'     # no code of a rule: it stands for the message that what is in a file cannot be read
SHARE = 2000                    # programs per share of the work
LIMIT = 10                      # seconds for a damaged copy

model = None                    # in each process: the loaded model of the checkout (Model)


class TooLong(BaseException):
    """A damaged copy took more than LIMIT seconds; no Exception, so that no code of the model catches it."""


def too_long(*_):
    raise TooLong


def failure(e):
    """An error of the model itself: its kind, the function it came from and its text. A frame without a name of its
    own, such as that of a lambda or a comprehension, is skipped for the one that called it, since PyPy 3.11 has more
    of them than CPython. How deep a recursion went before it ended is chance, so there the function is left out."""
    if isinstance(e, RecursionError):
        return f'RecursionError: {e}'
    names = [frame.name for frame in traceback.extract_tb(e.__traceback__) if not frame.name.startswith('<')]
    return f'{type(e).__name__} in {names[-1]}: {e}'


def is_too_deep(stop):
    """Did the stack of Python end where the checker computes a number of a Control (SRC-12)? Then an error elsewhere in the
    program is not all that a rule says of it."""
    return stop.split(':')[0] == 'depth'


class Model:
    """The model of a checkout, loaded once per process, with what its drivers know about programs."""

    def __init__(self, checkout):
        checkout = Path(checkout).resolve()
        sys.path.insert(0, str(checkout / 'model'))
        import spec                                    # noqa: PLC0415 (spec.py of the checkout, not of this tree)
        self.spec = spec
        self.reads = {}                                # what a program of the source files reads, and from where
        self.loaded = spec.Spec(str(checkout / 'docs')).load()
        if self.loaded.problems:
            raise SystemExit('the vault of the checkout has problems: ' + '; '.join(p for _, _, p in self.loaded.problems[:3]))
        self.ns = self.loaded.ns
        self.api = self.loaded.api()
        drivers = checkout / 'model' / 'drivers'
        self.small = runpy.run_path(str(drivers / 'small.py'))
        self.korpus = runpy.run_path(str(drivers / 'korpus.py'))

    def block(self, text):
        return self.spec.as_block(self.ns, text)

    def judge(self, source, text, ticks, size):
        """What the model says to one program, as the driver of its source or spec.py verdicts asks it: an example
        with the size it names or, without one, with (); a program of a driver with none (RASTER-17). A damaged copy
        is asked as the program it was made from, a kept program as an example."""
        if source == 'damaged' and hasattr(signal, 'SIGALRM'):         # Windows has none and waits
            signal.signal(signal.SIGALRM, too_long)
            signal.alarm(LIMIT)
        try:
            if source == 'files':
                return self.judge_file(*text)
            if source == 'voices':
                return self.judge_voices(text, ticks)
            if source == 'unfinished':
                return self.judge_unfinished(text)
            said = self.judge_small(text) if source == 'small' else self.judge_block(text, ticks, size)
            return ['left out', 'deeper than the stack of Python'] if said[:2] == ['open', 'depth'] else said
        except TooLong:
            return ['left out', f'more than {LIMIT} seconds']
        except Exception as e:                         # noqa: BLE001 (the model failed; the comparison says so)
            if source == 'damaged' and isinstance(e, MemoryError):
                return ['left out', 'more memory than there is']
            refused = REFUSED.fullmatch(str(e)) if isinstance(e, ValueError) else None
            if refused:
                return self.refused(int(refused[1]), refused[2], source, text, ticks, size)
            return ['crash', failure(e)]
        finally:
            if source == 'damaged' and hasattr(signal, 'SIGALRM'):
                signal.alarm(0)

    def refused(self, line, why, source, text, ticks, size):
        """What the model says where it refuses a line for this reason, with what it says of the program without its script: it
        refuses the line before it has looked at the program, or later, and the engine may say the findings beside its own
        refusal, or an error among them alone. A line between versions that is refused leaves no program."""
        rows = text.split('\n')
        without = '\n'.join(';;' if row.split()[:2] == [';;', '@'] else row for row in rows)    # as 72-sources reads them
        said = self.judge(source, without, ticks, size) if without != text else ['error', []]
        if said[0] in ('crash', 'left out'):
            return said
        question, findings = said[1:] if said[0] == 'open' else (None, said[1])
        return ['refused', line, why, findings, question]

    def judge_block(self, text, ticks, size):
        example, size = size is not None, tuple(size) if size else None
        ns, found = self.ns, []
        try:
            program = self.block(text)
            sized = self.spec.sized
            # an example names its size or gives (); the corpus driver gives none, as every driver (RASTER-17)
            given = sized(ns['check_text'], size) if example else ()
            findings, undetermined = ns['check_text'](program, *given)
            found = [[f.code, f.line] for f in findings]
            if any(map(is_too_deep, undetermined)):
                return ['open', 'depth', found]
            if any(ns['is_error'](f) for f in findings):
                return ['error', found]
            if undetermined:
                return ['open', undetermined[0].split(':')[0], found]
            try:
                if not example:                        # as korpus.py runs a file: values only
                    seen = [(v, []) for v in ns['run_program'](ns['read'](program), ticks)]
                else:                                  # as spec.py verdicts runs an example
                    session = ns.get('run_session')
                    seen = (session(program, ticks, *sized(session, size)) if session else
                            ns['run_ticks'](ns['read'](program), ticks, *sized(ns['run_ticks'], size)))
            except RecursionError:                     # as run_text says it in chapter 90-program
                return ['open', 'depth', found]
            out = ['values', found, [ns['show_value'](v) for v, _ in seen]]
            if example:
                out.append([[ns['show_effect'](e) for e in effects] for _, effects in seen])
            return out
        except ns['Unspecified'] as stop:
            return ['open', stop.question, found]

    def judge_small(self, text):
        """A small program, as small.py checks and runs it: the plain text, four ticks, values only."""
        api, ns = self.api, self.ns
        findings, undetermined = api.check_text(text)
        found = [[f.code, f.line] for f in findings]
        if any(map(is_too_deep, undetermined)):
            return ['open', 'depth', found]
        if any(api.is_error(f) for f in findings):
            return ['error', found]
        if undetermined:
            return ['open', undetermined[0].split(':')[0], found]
        ticks = self.small['TICKS']
        try:
            session = getattr(api, 'run_session', None)
            if session and '\n;; ===' in text:
                values = [v for v, _ in session(text, ticks)]
            else:
                values = api.run_program(api.read(text), ticks)
            return ['values', found, [ns['show_value'](v) for v in values]]
        except api.Unspecified as stop:
            return ['open', stop.question, found]
        except RecursionError:
            return ['open', 'depth', found]

    def judge_file(self, program, content):
        """What a program gives whose value is what its File reads, while these bytes stand in the file, each a character
        here; or in which line it cannot be read, as an error with a code of its own (FILE-45)."""
        ns = self.ns
        if program not in self.reads:
            found = [[f.code, f.line] for f in self.api.check_text(program)[0]]
            (tree, path, typ), = ns['file_types'](ns['gather'](ns['read'](program)))
            self.reads[program] = found, path, self.text(typ)
        found, path, typ = self.reads[program]
        if any(code.startswith('E-') for code, _ in found):
            return ['error', found]
        text = ns['text_in_bytes'](content.encode('latin-1'))
        try:
            shown = ns['show_value'](ns['value_in_file'](path, text, typ, program))
            return ['values', found, [REASON.sub(r'\1, \2"', shown)]]
        except ns['Unreadable'] as wrong:
            return ['error', [[UNREADABLE, wrong.args[0]]]]

    def judge_voices(self, text, ticks):
        """What the host does with the voices of a program in each tick, as voices_played says it, and in which place of
        its sound the tick finds each: that is what followed, which it asks for each of them, says beside it. Behind that
        stands what the program shows."""
        ns, places = self.ns, []
        text, swaps = voices.versions(text)
        found = [[f.code, f.line] for f in self.api.check_text(text)[0]]
        if any(code.startswith('E-') for code, _ in found):
            return ['error', found]
        played, shown = ns['voices_played'], []
        names = played.__globals__                     # a chapter about swaps has another followed
        followed, next_instant = names['followed'], names['next_instant']

        def heard(*asked):
            done = followed(*asked)
            places.append(done[-1][1])
            return done

        def seen(*asked):
            given = next_instant(*asked)
            shown.extend(ns['show_value'](value) for name, value, _ in given if name == 'main')
            return given

        names['followed'], names['next_instant'] = heard, seen
        try:
            played = played(text, voices.OUTPUT, ticks, swaps)
        except ns['Unspecified'] as stop:              # at a swap to one of the versions
            return ['open', stop.question, found]
        finally:
            names['followed'], names['next_instant'] = followed, next_instant
        places = iter(places)
        said = [', '.join(voice if voice.endswith(' endet') else f'{voice} {next(places)}' for voice in tick) for tick in played]
        return ['values', found, [ns['show_value'](' | '.join(tick)) for tick in zip(said, shown, strict=True)]]

    def judge_unfinished(self, text):
        """What `check` lists as unfinished in a program (HOLE-02), as unfinished_text says it, which passes over a
        version that the model does not get through."""
        ns, text = self.ns, self.block(text)
        for version in dict.fromkeys(v.text for v in ns['versions'](text)):
            try:
                ns['unfinished_in'](ns['read'](version))
            except ns['ReadError']:                    # it lists nothing of what cannot be read
                pass
            except ns['Unspecified'] as stop:
                return ['open', stop.question, []]
        # a type stands there by its name in the program, which bears the number of its module, or none (70-modules)
        said = [f'{line}: {re.sub(r"{[0-9]*}", "", what)}' for line, what in ns['unfinished_text'](text)]
        return ['values', [], [ns['show_value'](of) for of in said]]

    def text(self, node):
        """A type as it is written."""
        items = getattr(node, 'items', None)
        return node.text if items is None else f"({' '.join(map(self.text, items))})"

    def files(self, seed, rounds):
        """The cases of the source files: each content of files.jsonl, the same in Windows-1252, and damaged copies."""
        for line in FILES.read_text(encoding='utf-8').strip().split('\n'):
            definitions, path, typ, otherwise, content, _ = json.loads(line)
            program = f'{definitions}\n(File x :file "{path}" :type {typ} :else {otherwise} :watch true)\n(file x)'
            written = [content.encode('utf-8')]
            if not content.isascii():
                written.append(content.lstrip('\ufeff').encode('cp1252', 'replace'))
            copies = damage.copies_of_a_file(content, seed, rounds)
            written.extend(copy.encode('utf-8', 'surrogatepass') for copy in copies)
            for data in dict.fromkeys(written):
                yield 'files', data.decode('latin-1'), program, 1, None

    def cases(self, sources, seed=damage.SEED, rounds=damage.ROUNDS):
        """(source, case, program or None, ticks, size) for every program, in a fixed order; size as in a line. What is
        unfinished is asked of the programs of the sources beside it, and of all where none of these stands there."""
        lacking = {}
        asked = [source for source in sources if source != 'unfinished']
        for case in self.finished_cases(asked if set(asked) & set(PROGRAMS) else [*asked, *PROGRAMS], seed, rounds):
            if case[0] in asked:
                yield case
            text = case[2] or case[1]
            if case[0] in PROGRAMS and MAY_LACK.search(text):
                lacking[text] = None
        if 'unfinished' in sources:
            for text in lacking:
                yield 'unfinished', text, None, 0, None

    def finished_cases(self, sources, seed, rounds):
        """The same without what is unfinished."""
        if 'files' in sources:
            yield from self.files(seed, rounds)
        if 'voices' in sources:
            for program in voices.programs(seed, rounds):
                yield 'voices', program, None, voices.TICKS, None
        whole = []                                     # the programs damaged copies are made of
        for case in self.whole_cases([*sources, 'examples', 'korpus'] if 'damaged' in sources else sources):
            if case[0] in sources:
                yield case
            if case[0] in ('examples', 'korpus'):
                whole.append(case)
        if 'damaged' in sources:
            seen = {(program or case, ticks, str(size)) for _, case, program, ticks, size in whole}
            for _, case, program, ticks, size in whole:
                for copy in damage.copies(program or case, seed, rounds):
                    if (copy, ticks, str(size)) not in seen:
                        seen.add((copy, ticks, str(size)))
                        yield 'damaged', copy, None, ticks, size

    def whole_cases(self, sources):
        """The same for the programs that are written down or generated, all but the damaged copies."""
        spec, ns = self.spec, self.ns
        if 'kept' in sources:
            for line in KEPT.read_text(encoding='utf-8').strip().split('\n'):
                yield 'kept', json.loads(line)[0], None, 4, []
        if 'examples' in sources:
            programs = {}
            for b in spec.examples_of(self.loaded):
                want = b.want()
                if b.lang != 'fuga' or not want:       # ADR-0054 sentence 1: the examples in Fuga with attributes
                    continue
                asked = want['ticks'] if want.get('ticks', '').isdecimal() else max(
                    [len(want[k].split(',')) for k in ('value', 'effects') if k in want], default=0)
                key = (b.text, spec.size_of(want) or None)
                programs[key] = max(programs.get(key, 4), int(asked))
            for (text, size), ticks in sorted(programs.items(), key=lambda kv: (kv[0][0], kv[0][1] or ())):
                yield 'examples', text, None, ticks, list(size) if size else []
        if 'small' in sources:
            joined = self.small['joined']
            for definition, expression in self.small['all_programs'](self.api):
                yield 'small', joined(definition, expression), None, self.small['TICKS'], None
        if 'korpus' in sources:
            files, programs = self.korpus['programs_of'](self.api)
            for name, _ in files:
                yield 'korpus', name, str(programs.block(name)[0]), self.korpus['TICKS'], None


def start(checkout):
    global model
    model = Model(checkout)


def judge_share(share):
    return [model.judge(source, (program, case) if source == 'files' else program or case, ticks, size)
            for source, case, program, ticks, size in share]


def main(argv):
    argv, drawn = argv[1:], {'--seed': str(damage.SEED), '--rounds': str(damage.ROUNDS), '--with': '', '--part': ''}
    for option in drawn:
        if option in argv[:-1]:
            at = argv.index(option)
            drawn[option] = argv[at + 1]
            del argv[at:at + 2]
    if (not argv or not Path(argv[0]).is_dir() or any(a not in SOURCES for a in argv[1:])
            or not drawn['--rounds'].isdecimal() or drawn['--part'] not in PARTS):
        print(__doc__, file=sys.stderr)
        return 2
    checkout, sources = argv[0], argv[1:] or PARTS[drawn['--part']]
    start(checkout)
    cases = [case for case in model.cases(sources, drawn['--seed'], int(drawn['--rounds']))
             if drawn['--with'] in (case[2] or case[1])]
    shares = [cases[k:k + SHARE] for k in range(0, len(cases), SHARE)]
    cores = len(os.sched_getaffinity(0)) if hasattr(os, 'sched_getaffinity') else os.cpu_count() or 1
    if cores > 1 and len(shares) > 1:
        with ProcessPoolExecutor(min(cores, len(shares)), mp_context=multiprocessing.get_context('spawn'),
                                 initializer=start, initargs=(checkout,)) as pool:
            verdicts = pool.map(judge_share, shares)
    else:
        verdicts = map(judge_share, shares)
    out = sys.stdout
    for share, judged in zip(shares, verdicts):
        for (source, case, program, ticks, size), verdict in zip(share, judged):
            out.write(json.dumps([source, case, program, ticks, size, verdict], ensure_ascii=False) + '\n')
    return 0


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8', newline='\n')
    sys.exit(main(sys.argv))
