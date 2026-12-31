"""run.py: faults built into the engine and its comparison, one on at a time, and which of them nothing notices.

    python engine/mutation/run.py ANSWERS [--part K/N] [--jobs J] [--only REGEX] [--alone] [--chosen FILE]
    python engine/mutation/run.py --choose FILE [--every] [--before RESULTS] [--whole RESULTS]
    python engine/mutation/run.py --list FOLDER --chosen FILE --results FILE

The first form asks cargo-mutants for every fault it can build into the Rust code of `engine/`, writes them all into
one copy of it, each behind a switch, and turns on one after another: over the programs of ANSWERS, the file
`engine/conformance/model.py` writes, and with the tests that reach it. What cannot stand behind a switch it leaves to
cargo-mutants, which builds the engine anew for each (README.md); with `--alone` that is every fault. It prints one line
for each fault that nothing notices and ends with `Result: complete`; without that line the run did not come to its end
and says nothing about the engine. It writes into a folder of its own that it removes, and Cargo into `engine/target`.

The other two are for a run in parts (ADR-0205). The second writes down which faults a run computes: those that the last
run, whose results `--before` names, did not know, or whose function read otherwise then; with `--every`, and where
there was no such run, every fault. For all others it keeps what was found last, be it by the last run or by the last
one over every fault, whose results `--whole` names. With `--chosen` the first form takes the faults written down
there. Each part leaves what it found beside what it printed, as `part-*.jsonl`. The third form puts these parts, in a
folder, and what was kept together into the results of this run, and prints the list of what nothing notices and which
of it is new since the last run.
"""
import argparse
import collections
import datetime
import hashlib
import json
import math
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib

from together import MEMORY, NOTICED, SLOWER, TIME, Stop, Together, with_docs

HERE = pathlib.Path(__file__).resolve().parent
ENGINE = HERE.parent
VERSION = 'cargo-mutants 27.1.0'      # another version builds other faults: the number of them would say nothing
APART = 'src/apart.rs'                  # in probe/: what has a `const` or an iterator there must not get a switch
PROBE = {'src/tested.rs': 'CaughtMutant', 'src/untested.rs': 'MissedMutant', APART: 'CaughtMutant'}
COMPARISON = ('--features=conformance/answers', '--test=against_model')      # this test alone, without the others
IN_CODE = re.compile(r'\bmutants\s*::')      # an attribute of cargo-mutants, such as mutants::skip
LEAST = 60                            # seconds the tests of a stage may run in any case: --jobs faults run at once
UNNOTICED = '  UNNOTICED '
COMPLETE = 'Result: complete'
ENOUGH = 1400                         # faults for one part: about four hours on a machine of GitHub
BUILDING = 6_000_000_000              # bytes for one build of the engine: two compilers at once, each with more than 2


def cargo_mutants(folder, *args, **more):
    """Starts it in `engine/`, whatever the folder of the caller: there rust-toolchain.toml says which Rust builds."""
    return subprocess.run(['cargo', 'mutants', '--dir', folder, '--colors', 'never', *args],
                          cwd=ENGINE, text=True, **more)


def faults_in(folder, *args):
    """Every fault it can build there: name -> what it says of the fault."""
    done = cargo_mutants(folder, '--list', '--json', *args, stdout=subprocess.PIPE)
    if done.returncode:
        raise Stop(f'cargo mutants --list ended with {done.returncode}')
    return {fault['name']: fault for fault in json.loads(done.stdout)}


def outcomes(out):
    """What the last run of cargo-mutants into this folder found."""
    return json.loads((out / 'mutants.out' / 'outcomes.json').read_text(encoding='utf-8'))['outcomes']


def mutants(folder, out, chosen, everything, *args, **variables):
    """What cargo-mutants says to each chosen fault: name -> (package, summary)."""
    # It leaves out what an earlier run noticed (--iterate), so everything not chosen stands there as noticed. Its own
    # --re does not do: it lets every fault through that deletes a field.
    (out / 'mutants.out').mkdir(parents=True, exist_ok=True)
    others = sorted(set(everything) - set(chosen))
    (out / 'mutants.out' / 'caught.txt').write_text(''.join(f'{name}\n' for name in others), encoding='utf-8')
    done = cargo_mutants(folder, '--output', out, '--no-shuffle', '--iterate', *args,
                         env=os.environ | variables, stdout=sys.stderr)
    if done.returncode not in (0, 2, 3):      # 2: some are missed, 3: some ran out of time
        raise Stop(f'cargo mutants ended with {done.returncode}')
    found = {}
    # In every other case, such as a Cargo that was killed, nothing was found out about the fault.
    known = {'CaughtMutant', 'MissedMutant', 'Timeout', 'Unviable'}
    for outcome in outcomes(out):
        if outcome['scenario'] == 'Baseline':
            continue
        fault = outcome['scenario']['Mutant']
        if outcome['summary'] not in known:
            raise Stop(f'cargo mutants says {outcome["summary"]} to {fault["name"]}')
        # To cargo-mutants a compiler that was killed is one that refused the fault.
        log = (out / 'mutants.out' / outcome['log_path']).read_text(encoding='utf-8', errors='replace')
        if outcome['summary'] == 'Unviable' and 'signal: 9, SIGKILL' in log:
            raise Stop(f'something ended the compiler, perhaps for lack of memory, at {fault["name"]}')
        found[fault['name']] = (fault['package'], outcome['summary'])
    if set(found) != set(chosen):
        raise Stop(f'cargo mutants ran on {len(found)} faults, not on the {len(chosen)} chosen')
    return found


def place_of(fault):
    """Where a switch needs a form of its own, or cannot stand: outside every function, or for an iterator."""
    if not fault['function']:
        return 'in a const'
    if fault['genre'] == 'FnValue' and 'impl ' in fault['function']['return_type']:
        return 'with an impl'
    return ''


def kinds_of(fault):
    """What the run must have seen at the probe before it turns this fault on."""
    return {kind_of(fault), f'{fault["genre"]} {place_of(fault)}'.strip()}


def kind_of(fault):
    """What a fault does, without its place: `replace + with -`; for a function only that it gives something else."""
    what = {'BinaryOperator': r'replace \S+ with \S+', 'UnaryOperator': r'delete \S+'}.get(fault['genre'])
    if what:
        return re.search(f': ({what})', fault['name'])[1]
    return fault['genre'] + (f' {fault["replacement"]}' if fault['genre'] == 'MatchArmGuard' else '')


def probe(out, jobs):
    """The crate probe/ holds the same code twice. The run must notice every fault in the one file and none in the
    other, alone and behind a switch, and with a switch each must do what it does alone. A third file has what looks
    as if it could have a switch and must not get one. Gives the kinds of the faults it has seen there."""
    crate = HERE / 'probe'
    every = faults_in(crate)
    alone = mutants(crate, out, every, every, '--baseline', 'skip', '--timeout', '20', '--jobs', str(jobs))
    logs = {outcome['scenario']['Mutant']['name']: out / 'mutants.out' / outcome['log_path']
            for outcome in outcomes(out) if outcome['scenario'] != 'Baseline'}
    together = Together(crate, 'probe', every.values(), out, jobs)
    together.test()
    program, = together.programs()
    wrong, seen = [], set()
    for n, fault in together.faults.items():
        name = fault['name']
        if fault['file'] == APART and place_of(fault):
            if together.summary(n) != 'without a switch':
                wrong.append(f'{name}: has a switch, which does less than the fault')
            continue
        expected = {alone[name][1], together.summary(n)}
        if expected == {'Unviable', 'without a switch'}:
            continue                  # a lint: the run builds such a fault alone, and there it is refused
        if expected != {'Unviable'} and expected != {PROBE[fault['file']]}:
            wrong.append(f'{name}: alone {alone[name][1]}, with a switch {together.summary(n)}')
            continue
        # What the test prints where it fails: the value of each function.
        says = [re.search(r'^ *left: .*$', text, re.M) for text in (
            logs[name].read_text(encoding='utf-8'), together.said(program, [], 20, FAULT=str(n))[1])]
        if expected == {'CaughtMutant'} and (None in says or says[0][0] != says[1][0]):
            wrong.append(f'{name}: with a switch it does something else than alone')
        if expected != {'Unviable'}:
            seen |= kinds_of(fault)
    if wrong or not seen:
        raise Stop('\n'.join(['the faults in probe/ are not told apart:', *wrong]))
    return seen


def left_out():
    """What `.cargo/mutants.toml` leaves out. cargo-mutants does it too, but not for a fault that deletes a field."""
    file = ENGINE / '.cargo' / 'mutants.toml'
    entries = tomllib.loads(file.read_text(encoding='utf-8')) if file.exists() else {}
    return [re.compile(entry) for entry in entries.get('exclude_re', [])]


def nothing_hidden():
    """A fault is left out only in .cargo/mutants.toml, with its reason (ADR-0137), so not by a line of the code."""
    for path in ENGINE.rglob('*.rs'):
        if 'target' not in path.relative_to(ENGINE).parts and IN_CODE.search(path.read_text(encoding='utf-8')):
            raise Stop(f'{path} leaves faults out: only engine/.cargo/mutants.toml does that, with the reason')


def stages_of(file, out):
    """Which tests each stage runs, with which answers and the report of the engine as it is on them."""
    first = out / 'first.jsonl'
    with open(file, encoding='utf-8') as lines, open(first, 'w', encoding='utf-8') as few:
        few.writelines(line for line in lines if not line.startswith('["small"'))
    answered = []
    for answers in (first, pathlib.Path(file).resolve()):
        done = subprocess.run(['cargo', 'run', '--quiet', '--release', '--locked', '-p', 'conformance', '--',
                               str(answers), '--report'], cwd=ENGINE, text=True, stdout=subprocess.PIPE)
        report = out / f'{len(answered)}.report'
        report.write_text(done.stdout, encoding='utf-8')
        answered.append({'ANSWERS': str(answers), 'REPORT': str(report)})
    if done.returncode or not done.stdout.endswith('Result: ok\n'):
        raise Stop('the engine does not pass its comparison without a fault:\n' + done.stdout)
    few, every = answered
    return [(COMPARISON, few), ((), {}), (COMPARISON, every)]


class Unchanged:
    """A copy of the engine without a fault, outside the repository, in the folder of cargo-mutants' copies."""

    def __init__(self, copies):
        self.folder = copies / 'engine'
        shutil.copytree(ENGINE, self.folder, ignore=shutil.ignore_patterns('target', '__pycache__'))

    def cargo_test(self, stage, *args):
        tests, variables = stage
        return subprocess.run(['cargo', 'test', '--quiet', '--locked', '--workspace', *tests, *args],
                              cwd=self.folder, env=os.environ | variables, stdout=sys.stderr).returncode

    def seconds(self, stage):
        """Builds it anew and runs the tests, which must pass; gives how long they took."""
        (self.folder / 'src' / 'lib.rs').touch()
        if self.cargo_test(stage, '--no-run'):
            raise Stop('the tests do not build without a fault')
        began = time.time()
        if self.cargo_test(stage):
            raise Stop('the tests fail without a fault')
        return time.time() - began

    def notices(self, stage, out):
        """The comparison must fail at a report that is not the engine's: only so it notices a fault."""
        other = out / 'other.report'
        tests, variables = stage
        other.write_text(pathlib.Path(variables['REPORT']).read_text(encoding='utf-8') + '\n', encoding='utf-8')
        if not self.cargo_test((tests, variables | {'REPORT': str(other)})):
            raise Stop('the comparison passes with another report')


def missed(faults):
    return sorted(name for name, (_, summary) in faults.items() if summary == 'MissedMutant')


def all_in_one(chosen, kinds, stages, out, jobs):
    """What is said of each fault that can stand behind a switch, all of these kinds: name -> (package, summary)."""
    began = time.time()

    def tell(what):
        print(f'{(time.time() - began) / 60:.1f} minutes: {what}, {len(together.left())} faults left',
              file=sys.stderr, flush=True)
    together = Together(ENGINE, 'fugator', chosen.values(), out, jobs)
    tell('all in one engine')
    unseen = set().union(*(kinds_of(together.faults[n]) for n in together.left())) - kinds
    if unseen:
        raise Stop(f'probe/ has no fault of the kind {", ".join(sorted(unseen))}')
    # The comparison notices most and costs least, so it comes first; only what is left meets every program.
    for tests, variables in stages:
        if tests:
            together.hunt(variables['ANSWERS'])
            tell('the comparison')
            together.reports(variables['ANSWERS'], pathlib.Path(variables['REPORT']))
            tell('its own report')
        else:
            together.test()
            tell('the tests')
    return {fault['name']: (fault['package'], together.summary(n))
            for n, fault in together.faults.items() if n not in together.alone}


def one_by_one(chosen, everything, stages, out, jobs):
    """The same for the others: cargo-mutants builds the engine anew for each."""
    # LTO also joins the parts of one crate anew after every change: most of the computing time of a build.
    settings = {'CARGO_PROFILE_DEV_OPT_LEVEL': '1', 'CARGO_PROFILE_DEV_LTO': 'off', 'CARGO_PROFILE_DEV_DEBUG': '0'}
    # cargo-mutants puts its copies of the engine there, and all tests of a stage their files.
    copies = with_docs(out / 'copies')
    settings['TMPDIR'] = str(copies)
    if shutil.which('prlimit'):
        host = subprocess.run(['rustc', '-vV'], cwd=ENGINE, text=True, stdout=subprocess.PIPE).stdout
        host = re.search(r'^host: (.*)$', host, re.M)[1].upper().replace('-', '_')
        settings[f'CARGO_TARGET_{host}_RUNNER'] = f'prlimit --as={MEMORY}'
    # The last stage runs every program for few faults: there a better build costs less than it saves.
    stages = [(tests, settings | answers | ({'CARGO_PROFILE_DEV_OPT_LEVEL': '3'} if k == len(stages) else {}))
              for k, (tests, answers) in enumerate(stages, 1)]
    jobs = min(jobs, max(1, os.sysconf('SC_PAGE_SIZE') * os.sysconf('SC_PHYS_PAGES') // BUILDING))
    unchanged = Unchanged(copies)
    unchanged.notices(stages[0], out)
    faults = {}
    for stage in stages:
        tests, variables = stage
        limit = max(LEAST, math.ceil(SLOWER * unchanged.seconds(stage)))
        # The tests of the whole workspace, also for a fault in one crate of it: the comparison finds what the
        # engine does wrong. --cargo-arg, not `--`: so it holds for building the tests too, not only for running.
        found = mutants(ENGINE, out / 'engine', chosen, everything, '--workspace', '--test-workspace', 'true',
                        '--baseline', 'skip', '--jobs', str(jobs), '--timeout', str(limit),
                        *(f'--cargo-arg={test}' for test in tests), **variables)
        # Only the second stage builds everything, the program `fugator` too: a fault can turn out there as one that
        # cannot be built. What it could build, the third must build as well.
        if stage is stages[-1] and any(summary == 'Unviable' for _, summary in found.values()):
            raise Stop('a fault that could be built in the second stage cannot be built in the third')
        faults |= found
        chosen = missed(faults)
        if not chosen:
            break
    for stage in stages:              # had the machine given out, everything would be noticed or not be built
        unchanged.seconds(stage)
    return faults


def ask_for_the_tool():
    """It must be there, in the one version."""
    if not shutil.which('cargo-mutants'):
        raise Stop(f'{VERSION} is missing: cargo install --locked cargo-mutants@{VERSION.split()[1]}')
    version = subprocess.run(['cargo', 'mutants', '--version'], text=True, stdout=subprocess.PIPE).stdout.strip()
    if version != VERSION:
        raise Stop(f'this is {version}, not {VERSION}')


def to_judge(everything):
    """All of these faults but those that `.cargo/mutants.toml` leaves out."""
    nothing_hidden()
    without = left_out()
    return [name for name in everything if not any(entry.search(name) for entry in without)]


def run(args):
    ask_for_the_tool()
    everything = faults_in(ENGINE, '--workspace')
    chosen = [name for name in to_judge(everything) if re.search(args.only or '', name)]
    if args.chosen:
        compute = set(json.loads(pathlib.Path(args.chosen).read_text(encoding='utf-8'))['compute'])
        if not compute <= set(chosen):
            raise Stop(f'{args.chosen} was written for another state of the engine')
        chosen = [name for name in chosen if name in compute]
    if args.part:
        k, n = map(int, args.part.split('/'))
        chosen = chosen[k - 1::n]
    if not chosen:
        raise Stop('no fault is chosen')
    out = pathlib.Path(tempfile.mkdtemp(prefix='engine-mutation-'))
    faults, after = {}, []
    try:
        for folder in ('probe', 'together', 'alone'):
            (out / folder).mkdir()
        kinds = probe(out / 'probe', args.jobs)
        stages = stages_of(args.answers, out)
        began = time.time()
        if not args.alone:
            faults = all_in_one({name: everything[name] for name in chosen}, kinds, stages, out / 'together',
                                args.jobs)
        after.append(time.time() - began)
        alone = [name for name in chosen if name not in faults]
        if alone:
            faults |= one_by_one(alone, everything, stages, out / 'alone', args.jobs)
        after.append(time.time() - began - after[0])
    finally:
        shutil.rmtree(out, ignore_errors=True)
    count = collections.Counter(summary for _, summary in faults.values())
    chosen = missed(faults)
    print(f'Faults: {len(faults)}, cannot be built: {count["Unviable"]}, '
          f'noticed by a failure: {count[NOTICED]}, noticed by the time: {count[TIME]}, '
          f'unnoticed: {len(chosen)}')
    print(f'Minutes: {after[0] / 60:.1f} in one engine, {after[1] / 60:.1f} for {len(alone)} built one by one')
    for name in chosen:
        print(f'{UNNOTICED}{faults[name][0]} {name}')
    if args.results:
        found = {name: summary for name, (_, summary) in faults.items()}
        write_lines(args.results, [found])
    print(COMPLETE)


def write_lines(file, lines):
    """All of it or nothing: whoever finds the file finds the whole."""
    file = pathlib.Path(file)
    beside = file.with_name(file.name + '.new')
    beside.write_text(''.join(json.dumps(line, ensure_ascii=False) + '\n' for line in lines), encoding='utf-8')
    beside.replace(file)


def read_lines(file):
    with open(file, encoding='utf-8') as lines:
        return [json.loads(line) for line in lines]


def without_place(name):
    """A fault by its file and what it does: a line put in above it moves its place, not the fault."""
    return re.sub(r':\d+:\d+: ', ': ', name)


def marked(folder, everything):
    """Each fault with what it is known by as long as its function reads the same: the file, the name and the text of
    the function, the place in there and what it does. Outside of every function the whole file stands for one."""
    texts, marks = {}, {}
    for name, fault in everything.items():
        file = fault['file']
        if file not in texts:
            texts[file] = (folder / file).read_text(encoding='utf-8').split('\n')
        around = fault['function'] or {'function_name': '', 'span': None}
        first, last = (around['span']['start']['line'], around['span']['end']['line']) if around['span'] else (1, None)
        text = hashlib.sha256('\n'.join(texts[file][first - 1:last]).encode()).hexdigest()[:16]
        at = fault['span']['start']
        marks[name] = [file, around['function_name'], text, at['line'] - first, at['column'], fault['genre'],
                       fault['replacement']]
    return marks


def results_of(file):
    """What an earlier run left: what it says of itself, and its faults; nothing where it had other faults to build."""
    if not file:
        return None, []
    head, *found = read_lines(file)
    return (head, found) if head['version'] == VERSION else (None, [])


def to_keep(marks, last, whole):
    """What still holds of the faults with these marks: name -> what the last run left of it. Where the last run over
    every fault has computed it at a later state of main, that counts: such a run can end after those of later days."""
    def by_mark(results):
        there = collections.defaultdict(list)      # two functions of one name can read the same
        for result in results:
            there[json.dumps(result['mark'])].append(result)
        return there
    last, whole, kept = by_mark(last), by_mark(whole), {}
    for name, mark in marks.items():
        mark = json.dumps(mark)
        if last[mark]:
            result = last[mark].pop(0)
            other = whole[mark].pop(0) if whole[mark] else result
            kept[name] = max(result, other, key=lambda result: result['state'])
    return kept


def choice_told_apart():
    """The choice at a copy of probe/ in which one line is new, one function changed and one moved to another file: it
    must take what changed and what the last run did not know, and keep all else with what was found of it last."""
    def where(fault):
        return fault['file'], fault['function']['function_name'] if fault['function'] else ''
    tested, *_ = PROBE
    with tempfile.TemporaryDirectory(prefix='engine-mutation-') as folder:
        crate = pathlib.Path(folder) / 'probe'
        shutil.copytree(HERE / 'probe', crate, ignore=shutil.ignore_patterns('target'))
        faults = faults_in(crate)
        marks = marked(crate, faults)
        last = [{'mark': mark, 'state': 3 if where(faults[name]) == (tested, 'sums') else 1}
                for name, mark in marks.items() if where(faults[name]) != (tested, 'joined')]
        whole = [{'mark': mark, 'state': 2} for mark in marks.values()]
        code = (crate / tested).read_text(encoding='utf-8')
        moved = re.search(r'^pub fn kind\(.*?^}\n', code, re.M | re.S)[0]
        code = code.replace(moved, '').replace('pub fn turned(', '// One more line.\npub fn turned(')
        (crate / tested).write_text(code.replace('    -n\n', '    { -n }\n'), encoding='utf-8')
        with open(crate / APART, 'a', encoding='utf-8') as other:
            other.write('\n' + moved)
        faults = faults_in(crate)
        kept = to_keep(marked(crate, faults), last, whole)
    anew = {(tested, 'negated'), (tested, 'joined'), (APART, 'kind'), (tested, ''), (APART, '')}
    if {where(faults[name]) for name in faults if name not in kept} != anew or any(
            where(faults[name]) in anew or result['state'] != (3 if where(faults[name]) == (tested, 'sums') else 2)
            for name, result in kept.items()):
        raise Stop('the choice does not hold at probe/: it takes or keeps other faults than it must')


def choose(args):
    """Writes down what this run computes and what it keeps, and says how many faults and parts that is."""
    def git(*what):
        return subprocess.run(['git', *what], cwd=ENGINE, text=True, stdout=subprocess.PIPE, check=True).stdout.strip()
    ask_for_the_tool()
    choice_told_apart()
    everything = faults_in(ENGINE, '--workspace')
    marks = marked(ENGINE, {name: everything[name] for name in to_judge(everything)})
    (head, last), (first, whole) = results_of(args.before), results_of(args.whole)
    kept = {} if args.every else to_keep(marks, last, whole)
    compute = [name for name in marks if name not in kept]
    parts = list(range(1, math.ceil(len(compute) / ENOUGH) + 1))
    # The state counts the commits of main: of two results the one of the later state is the later one.
    now = {'commit': git('rev-parse', 'HEAD'), 'state': int(git('rev-list', '--count', '--first-parent', 'HEAD')),
           'day': datetime.datetime.now(datetime.UTC).date().isoformat()}
    before = [some['all'] for some in (head, first) if some]
    about = {'version': VERSION, **now, 'all': max(before, key=lambda run: run['state']) if kept else now}
    chosen = {'about': about, 'compute': compute, 'parts': parts,
              'kept': {name: [result['summary'], result['state']] for name, result in kept.items()},
              'faults': {name: [everything[name]['package'], mark] for name, mark in marks.items()},
              'unnoticed': [without_place(f'{fault["package"]} {fault["name"]}') for fault in last
                            if fault['summary'] == 'MissedMutant'] if head else None}
    pathlib.Path(args.choose).write_text(json.dumps(chosen, ensure_ascii=False), encoding='utf-8')
    print(f'count={len(compute)}')
    print(f'parts={parts}')
    print(f'kind={"night" if kept else "all"}')


def listed(args):
    """Puts the parts and what was kept together: the results of the whole, and the list of what nothing notices."""
    chosen = json.loads(pathlib.Path(args.chosen).read_text(encoding='utf-8'))
    about, faults, before = chosen['about'], chosen['faults'], chosen['unnoticed']
    found = {}
    for part in chosen['parts']:      # there can be more of them, from before the whole run was started again
        for some in read_lines(pathlib.Path(args.list) / f'part-{part}.jsonl'):
            found |= {name: [summary, about['state']] for name, summary in some.items()}
    if set(found) != set(chosen['compute']):
        raise Stop(f'the parts judged {len(found)} faults, not the {len(chosen["compute"])} chosen')
    found |= chosen['kept']
    write_lines(args.results, [about, *({'name': name, 'package': package, 'mark': mark, 'summary': found[name][0],
                                         'state': found[name][1]} for name, (package, mark) in faults.items())])
    count = collections.Counter(summary for summary, _ in found.values())
    left = sorted(f'{faults[name][0]} {name}' for name, (summary, _) in found.items() if summary == 'MissedMutant')
    print(f'Faults: {len(found)}, cannot be built: {count["Unviable"]}, noticed by a failure: {count[NOTICED]}, '
          f'noticed by the time: {count[TIME]}, unnoticed: {len(left)}')
    print(f'Computed in this run: {len(chosen["compute"])}. Of every other fault this is what was found last. All '
          f'faults were computed last on {about["all"]["day"]}, at {about["all"]["commit"][:10]}.')
    known = collections.Counter(before)
    new, old = [], []
    for name in left:
        there = before is None or known[without_place(name)] > 0
        known[without_place(name)] -= 1
        (old if there else new).append(name)
    for title, names in (('New since the last run', new), ('Unnoticed' if before is None else 'There before', old)):
        if names or before is not None:
            print('\n'.join(['', f'{title}: {len(names)}', *(['```', *names, '```'] if names else [])]))


def main():
    parser = argparse.ArgumentParser(description='Faults in the engine that nothing notices; README.md says how.')
    parser.add_argument('answers', nargs='?', help='what the model says, from engine/conformance/model.py')
    parser.add_argument('--part', metavar='K/N', help='part K of N of the faults, from 1/N to N/N')
    parser.add_argument('--alone', action='store_true', help='build the engine anew for every fault')
    parser.add_argument('--jobs', type=int, default=os.cpu_count())
    parser.add_argument('--only', metavar='REGEX', help='only the faults whose name matches')
    parser.add_argument('--choose', metavar='FILE', help='write down which faults a run computes and what it keeps')
    parser.add_argument('--every', action='store_true', help='with --choose: every fault, whatever is known')
    parser.add_argument('--before', metavar='RESULTS', help='with --choose: what the last run left')
    parser.add_argument('--whole', metavar='RESULTS', help='with --choose: what the last run over every fault left')
    parser.add_argument('--chosen', metavar='FILE', help='only the faults that --choose wrote down there')
    parser.add_argument('--list', metavar='FOLDER', help='put the parts of a run in this folder together')
    parser.add_argument('--results', metavar='FILE', help='where to leave what was found of each fault')
    args = parser.parse_args()
    if sum(map(bool, (args.answers, args.choose, args.list))) != 1:
        parser.error('either a file of answers or --choose or --list')
    if args.list and not (args.chosen and args.results):
        parser.error('--list needs --chosen and --results')
    try:
        if args.list:
            listed(args)
        elif args.choose:
            choose(args)
        else:
            run(args)
    except Stop as stop:
        print(stop, file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
