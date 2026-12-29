"""together.py: every fault in one copy of a crate, each behind a switch, and what notices one that is on.

`run.py` uses it. `switch/` writes the faults into the copy, `hunt/` turns them on over the programs of the comparison,
and this file does it for the tests. A fault that it cannot judge so it leaves in `alone`: for one build of its own.
"""
import collections
import concurrent.futures
import contextlib
import itertools
import json
import os
import pathlib
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
import tomllib

HERE = pathlib.Path(__file__).resolve().parent
SLOWER = 5                            # how many times as long as without a fault the tests may run with it
LEAST = 20                            # seconds they may run in any case
MEMORY = 3_000_000_000                # bytes for one test program: a fault can make a loop that never ends eat all
HUNTING = 4_000_000_000               # bytes for the hunt, which has a fault on in each of its threads, and
STACK = 1 << 30                       # for the stack of each
QUICK = 1                             # seconds: tests that take less run in one process, one after the other
ALONE = ('--quiet', '--test-threads=1', '--exact')      # and the names of the tests to run
SHARED = ('CARGO_TARGET_TMPDIR', 'UdpSocket')      # in the code of a test program: a folder, the ports of the machine
NOTICED, TIME = 'CaughtMutant', 'Timeout'      # as cargo-mutants calls them
SILENT, TELLS, SLOW, ENDS = range(4)      # faults of its own (switch/src/fault.rs); the numbers of the others follow
# Errors that come from the form a switch needs, not from the fault: every other error with a number, at what the
# fault puts there, would be the same if it stood there alone.
OF_THE_SWITCH = {'E0004', 'E0282', 'E0283', 'E0381', 'E0382', 'E0499', 'E0502', 'E0503', 'E0505', 'E0506', 'E0507',
                 'E0515', 'E0597', 'E0716'}


class Stop(Exception):
    """The run cannot say anything about the engine."""


Place = collections.namedtuple('Place', 'kind start end faults')
Program = collections.namedtuple('Program', 'path folder lock')      # lock: all runs of it share what is in SHARED
Test = collections.namedtuple('Test', 'program name seconds reached')


def with_docs(folder):
    """The folder for a copy of the engine, with `docs/` in it as beside the engine: a test may read the specification."""
    folder.mkdir(parents=True)
    (folder / 'docs').symlink_to(HERE.parent.parent / 'docs')
    return folder


class Together:
    def __init__(self, folder, root, faults, out, jobs):
        """`faults`: what cargo-mutants says of each; `root`: the crate in `folder` that all others use."""
        self.root, self.jobs, self.out = root, jobs, out
        self.faults = dict(enumerate(faults, ENDS + 1))
        self.source, self.folder = folder, with_docs(out / 'together') / folder.name
        shutil.copytree(folder, self.folder, ignore=shutil.ignore_patterns('target', '__pycache__'))
        toolchain = tomllib.loads((HERE.parent / 'rust-toolchain.toml').read_text(encoding='utf-8'))['toolchain']
        # A switch gives warnings of its own; what the compiler denies it denies in the copy too.
        self.settings = {'RUSTUP_TOOLCHAIN': toolchain['channel'], 'RUSTFLAGS': '-A warnings',
                         'CARGO_TARGET_DIR': str(out / 'target'), 'CARGO_PROFILE_DEV_DEBUG': '0',
                         'CARGO_PROFILE_DEV_OPT_LEVEL': '2'}
        self.found = {}               # number -> how it was noticed
        self.unbuilt, self.alone = set(), set()
        self.places = {}
        self.tests = None
        self.write_all()

    def left(self):
        """The faults behind a switch that nothing has noticed yet."""
        return [n for n in self.faults if n not in self.found and n not in self.unbuilt and n not in self.alone]

    def summary(self, n):
        """What cargo-mutants would say of the fault."""
        if n in self.alone:
            return 'without a switch'
        return 'Unviable' if n in self.unbuilt else self.found.get(n, 'MissedMutant')

    # The copy.

    def write_all(self):
        """Writes the faults into the copy, less those that do not build there, until it builds."""
        while True:
            self.write()
            errors = self.errors()
            if not errors:
                return
            before = len(self.left())
            print(f'{before} faults in one: {len(errors)} errors', file=sys.stderr, flush=True)
            for error in errors:
                self.blame(error)
            if len(self.left()) == before:
                raise Stop('the copy with every fault does not build:\n' + errors[0]['rendered'])

    def write(self):
        for file in {'src/lib.rs'} | {fault['file'] for fault in self.faults.values()}:
            shutil.copyfile(self.source / file, self.folder / file)
        table, places = self.out / 'faults.tsv', self.out / 'places.tsv'
        with open(table, 'w', encoding='utf-8') as lines:
            for n in self.left():
                fault = self.faults[n]
                at = fault['span']['start']
                lines.write(f'{n}\t{fault["file"]}\t{fault["genre"]}\t{at["line"]}\t{at["column"]}\t'
                            f'{fault["replacement"]}\n')
        done = subprocess.run(['cargo', 'run', '--quiet', '--release', '--locked', '--', str(table), str(self.source),
                               str(self.folder), self.root, str(places)], cwd=HERE / 'switch', text=True,
                              stdout=subprocess.PIPE)
        if done.returncode:
            raise Stop(f'switch ended with {done.returncode}')
        for line in done.stdout.splitlines():
            kind, n = line.split()
            {'never': self.unbuilt, 'alone': self.alone}[kind].add(int(n))
        self.places = collections.defaultdict(list)
        for line in places.read_text(encoding='utf-8').splitlines():
            kind, file, start, end, numbers = line.split('\t')
            self.places[file].append(Place(kind, int(start), int(end), [int(n) for n in numbers.split(',')]))

    def cargo(self, *args, **more):
        return subprocess.run(['cargo', *args], cwd=self.folder, text=True, env=os.environ | self.settings, **more)

    def errors(self):
        """What the compiler refuses. Some it says only where it builds, such as `u32::MAX + 1`, so it does that too."""
        for command in (['check', '--all-targets'], ['test', '--no-run']):
            done = self.cargo(*command, '--workspace', '--message-format=json',
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            said = [json.loads(line) for line in done.stdout.splitlines() if line.startswith('{')]
            said = [line['message'] for line in said if line.get('reason') == 'compiler-message']
            errors = [message for message in said if message['level'] == 'error' and message['spans']]
            if done.returncode and not errors:
                raise Stop('the copy with every fault does not build:\n' + done.stderr[-3000:])
            if errors:
                return errors
        return []

    def blame(self, error):
        """Takes the faults out that this error stands at."""
        code = (error['code'] or {}).get('code')
        spans = [span for span in error['spans'] if span['is_primary']]
        others = [span for span in error['spans'] if not span['is_primary']]
        others += [span for child in error['children'] for span in child['spans']]
        usual = {'match'} if code == 'E0004' else {'switch', 'instead'}
        for some, kinds in ((spans, usual), (others, usual), (spans, {'gives'})):
            hit = False
            for span in map(self.outside, some):
                inside = [place for place in self.places[self.file_of(span)]
                          if place.start <= span['byte_start'] and span['byte_end'] <= place.end
                          and place.kind in kinds]
                if not inside:
                    continue
                place = min(inside, key=lambda place: place.end - place.start)
                # A lint, such as `arithmetic_overflow`, depends on the code around too, which may stand behind other
                # switches: whether it is there without them only a build of its own can say.
                is_a_lint = code is not None and code.islower()
                own = place.kind == 'instead' and code not in OF_THE_SWITCH and not is_a_lint
                (self.unbuilt if own else self.alone).update(place.faults)
                hit = True
            if hit:
                return

    def outside(self, span):
        """The place in the code itself, for one in a macro that it calls."""
        while span['expansion'] and self.file_of(span) not in self.places:
            span = span['expansion']['span']
        return span

    def file_of(self, span):
        path = self.folder / span['file_name']
        return os.path.relpath(path, self.folder)

    # The programs of the comparison.

    def hunt(self, answers):
        """Turns on each fault left at every program of `answers` that reaches it."""
        done = self.cargo('build', '--quiet', '--release', '--manifest-path', 'mutation/hunt/Cargo.toml')
        if done.returncode:
            raise Stop('the hunt does not build')
        few = self.out / 'few'
        with open(answers, encoding='utf-8') as lines, open(few, 'w', encoding='utf-8') as some:
            some.writelines(itertools.islice(lines, 100))
        if self.hunted([ENDS], few) != ({}, {ENDS}):
            raise Stop('the hunt does not find the fault that ends it')
        found, ended = self.hunted([SILENT, TELLS, SLOW, *self.left()], answers)
        for n, expected in ((SILENT, None), (TELLS, NOTICED), (SLOW, TIME)):
            if found.pop(n, None) != expected:
                raise Stop(f'the hunt does not tell its own faults apart: {n}')
        self.found |= found
        self.alone |= ended

    def hunted(self, numbers, answers):
        """How the hunt noticed each of these faults, and those that may have ended it."""
        said, now, list_ = self.out / 'said', self.out / 'now', self.out / 'list'
        said.write_text('')
        ended = set()
        while True:
            list_.write_text(''.join(f'{n}\n' for n in numbers if n not in ended))
            done = subprocess.run(['prlimit', f'--as={HUNTING + self.jobs * STACK}',
                                   self.out / 'target' / 'release' / 'hunt', list_, said, now, answers, str(self.jobs)],
                                  stderr=subprocess.PIPE, text=True)
            lines = said.read_text().splitlines()
            found = {int(n): NOTICED if kind == 'noticed' else TIME
                     for kind, _, n in (line.partition(' ') for line in lines) if kind in ('noticed', 'time')}
            if done.returncode == 0 and lines[-1] == 'end':
                return found, ended
            if done.returncode == 3 and lines[-1].startswith('time '):
                continue
            # The process ended with these on, and nobody knows which of them it was, only that it was none of these
            # three. Where another thread has noticed them meanwhile, they do not come on again.
            on = {int(n) for n in now.read_text().split()} if now.exists() else set()
            on -= {SILENT, TELLS, SLOW}
            if done.returncode >= 0 or not on:
                raise Stop(f'the hunt ended with {done.returncode}: {done.stderr[-2000:]}')
            ended |= on - set(found)

    def reports(self, answers, report):
        """The faults in the program `conformance` itself: is its report another one?"""
        done = self.cargo('build', '--quiet', '--release', '-p', 'conformance')
        if done.returncode:
            raise Stop('the comparison does not build')
        program = Program(self.out / 'target' / 'release' / 'conformance', self.folder, None)
        expected = report.read_text(encoding='utf-8')

        def judged(n, file=answers, seconds=3600):
            kind, said, _ = self.said(program, [file, '--report'], seconds, FAULT=str(n))
            return kind or (NOTICED if said != expected else None)

        def unchanged():
            if judged(SILENT):
                raise Stop('with the switches the comparison says something else, though no fault is on')
        began = time.time()
        unchanged()
        seconds = max(LEAST, SLOWER * (time.time() - began))
        if not judged(SILENT, self.out / 'few'):
            raise Stop('another report goes unnoticed')
        self.each(lambda n: (n, judged(n, seconds=seconds)),
                  [n for n in self.left() if self.faults[n]['package'] == 'conformance'])
        unchanged()                   # had the machine given out, every fault would be noticed

    # The tests.

    def programs(self):
        done = self.cargo('test', '--workspace', '--no-run', '--message-format=json',
                          stdout=subprocess.PIPE)
        if done.returncode:
            raise Stop('the tests do not build with every fault')
        for line in done.stdout.splitlines():
            line = json.loads(line) if line.startswith('{') else {}
            if line.get('executable') and line['profile']['test']:
                code = pathlib.Path(line['target']['src_path']).read_text(encoding='utf-8')
                yield Program(line['executable'], pathlib.Path(line['manifest_path']).parent,
                              threading.Lock() if any(what in code for what in SHARED) else None)

    def reach(self):
        """Runs each test without a fault: it must pass, and says how long it takes and what it reaches. That is two
        runs at once, as later with two faults: a test that then fails would say that it notices them."""
        tests, runs = [], []
        for program in self.programs():
            listed = subprocess.run([program.path, '--list', '--format', 'terse'], cwd=program.folder, text=True,
                                    stdout=subprocess.PIPE, check=True).stdout
            for line in listed.splitlines():
                if line.endswith(': test'):
                    name = line.removesuffix(': test')
                    tests.append((program, name))
                    # To write down what it reaches takes a test longer than a fault does.
                    runs += [(program, name, 'REACHED'), (program, name, 'FAULT')]

        def one(run):
            program, name, variable = run
            with tempfile.TemporaryDirectory(dir=self.out) as folder:
                value = folder if variable == 'REACHED' else str(SILENT)
                kind, _, seconds = self.said(program, [*ALONE, name], 3600, **{variable: value})
                if kind:
                    raise Stop(f'the test {name} fails without a fault')
                return seconds, {int(n) for n in os.listdir(folder)}
        with concurrent.futures.ThreadPoolExecutor(self.jobs) as pool:
            said = list(pool.map(one, runs))
        self.tests = [Test(program, name, seconds, reached)
                      for (program, name), (_, reached), (seconds, _) in zip(tests, said[::2], said[1::2])]
        self.tests.sort(key=lambda test: test.seconds)

    def test(self):
        """Turns on each fault left in the tests that reach it, the quick ones first."""
        if self.tests is None:
            self.reach()
        by = collections.defaultdict(list)
        for test in self.tests:
            for n in test.reached:
                by[n].append(test)

        def one(n):
            runs = collections.defaultdict(list)
            for test in by[n]:
                runs[test.program, None if test.seconds < QUICK else test.name].append(test)
            for (program, _), tests in sorted(runs.items(), key=lambda run: sum(test.seconds for test in run[1])):
                seconds = max(LEAST, SLOWER * sum(test.seconds for test in tests))
                kind, *_ = self.said(program, [*ALONE, *(test.name for test in tests)], seconds, FAULT=str(n))
                if kind:
                    return n, kind
            return n, None
        self.each(one, self.left())
        self.reach()                  # had the machine given out, every fault would be noticed

    def each(self, one, numbers):
        with concurrent.futures.ThreadPoolExecutor(self.jobs) as pool:
            for k, (n, kind) in enumerate(pool.map(one, numbers), 1):
                if kind:
                    self.found[n] = kind
                if k % 100 == 0:
                    print(f'{k} of {len(numbers)}', file=sys.stderr, flush=True)

    def said(self, program, args, seconds, **variables):
        """How a run of the program ended, None if well, what it printed and how long it took."""
        with tempfile.TemporaryDirectory(dir=self.out) as folder, program.lock or contextlib.nullcontext():
            with open(pathlib.Path(folder) / 'printed', 'w+', encoding='utf-8') as printed:
                began = time.time()
                process = subprocess.Popen(
                    ['prlimit', f'--as={MEMORY}', program.path, *args], cwd=program.folder, start_new_session=True,
                    env=os.environ | {'TMPDIR': folder} | variables, stdout=printed, stderr=subprocess.DEVNULL,
                    stdin=subprocess.DEVNULL)
                try:
                    code = process.wait(seconds)
                except subprocess.TimeoutExpired:
                    code = None
                took = time.time() - began
                with contextlib.suppress(ProcessLookupError):      # it, or what it started
                    os.killpg(process.pid, signal.SIGKILL)
                process.wait()
                printed.seek(0)
                text = printed.read()
        return {None: TIME, 0: None}.get(code, NOTICED), text, took
