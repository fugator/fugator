"""run.py: faults built into the engine and its comparison one at a time, and which of them nothing notices.

    python engine/mutation/run.py ANSWERS [--part K/N] [--jobs J] [--only REGEX]
    python engine/mutation/run.py --list FOLDER [--before FOLDER]

The first form asks cargo-mutants for every fault it can build into the Rust code of `engine/` and runs the
tests on each, in two stages (README.md): first with the programs of the examples and of the corpus, then, for
the faults left, with every program in ANSWERS, the file `engine/conformance/model.py` writes. It prints one
line for each fault that nothing notices and ends with `Result: complete`; without that line the run did not come to
its end and says nothing about the engine. It writes only into a folder of its own that it removes.

The second form puts what the parts of one run printed, `part-*.txt` in a folder, together into one list, and says
which faults of it an earlier run, if there is one, did not name.
"""
import argparse
import collections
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

HERE = pathlib.Path(__file__).resolve().parent
ENGINE = HERE.parent
VERSION = 'cargo-mutants 27.1.0'      # another version builds other faults: the number of them would say nothing
PROBE = {'tested': 'CaughtMutant', 'untested': 'MissedMutant'}      # probe/src/lib.rs, by function
NOTICED = ('CaughtMutant', 'Timeout')
FEATURES = ('--features', 'conformance/answers')
SLOWER = 5                            # how many times as long as without a fault the tests may run
MEMORY = 1_500_000_000                # bytes for one test program: a fault can make a loop that never ends eat all
UNNOTICED = '  UNNOTICED '
COMPLETE = 'Result: complete'


class Stop(Exception):
    """The run cannot say anything about the engine."""


def mutants(folder, out, *args, **variables):
    """What cargo-mutants says to each fault: package and name -> (function, summary)."""
    done = subprocess.run(
        ['cargo', 'mutants', '--dir', folder, '--output', out, '--no-shuffle', '--colors', 'never', *args],
        env=os.environ | variables, text=True, stdout=sys.stderr)
    if done.returncode not in (0, 2, 3):      # 2: some are missed, 3: some ran out of time
        raise Stop(f'cargo mutants ended with {done.returncode}')
    found = {}
    for outcome in json.loads((out / 'mutants.out' / 'outcomes.json').read_text())['outcomes']:
        if outcome['scenario'] == 'Baseline':
            continue
        fault = outcome['scenario']['Mutant']
        function = (fault['function'] or {}).get('function_name', '')
        found[f"{fault['package']} {fault['name']}"] = (function, outcome['summary'])
    return found


def probe(out):
    """At the crate probe/ the run must notice every fault in one function and none in the other."""
    seen = collections.defaultdict(set)
    for function, summary in mutants(HERE / 'probe', out).values():
        seen[function].add(summary)
    if seen != {function: {summary} for function, summary in PROBE.items()}:
        raise Stop(f'the faults in probe/ are not told apart: {dict(seen)}')


def stages_of(file, out):
    """The two files of answers, each with the report of the engine as it is: what every fault is held against."""
    first = out / 'first.jsonl'
    with open(file, encoding='utf-8') as lines, open(first, 'w', encoding='utf-8') as few:
        few.writelines(line for line in lines if not line.startswith('["small"'))
    stages = []
    for answers in (first, pathlib.Path(file).resolve()):
        done = subprocess.run(['cargo', 'run', '--quiet', '--release', '--locked', '-p', 'conformance', '--',
                               str(answers), '--report'], cwd=ENGINE, text=True, stdout=subprocess.PIPE)
        report = out / f'{len(stages)}.report'
        report.write_text(done.stdout, encoding='utf-8')
        stages.append({'ANSWERS': str(answers), 'REPORT': str(report)})
    if done.returncode or not done.stdout.endswith('Result: ok\n'):
        raise Stop('the engine does not pass its comparison without a fault:\n' + done.stdout)
    return stages


def without_a_fault(variables, out):
    """Runs the tests on the engine as it is; gives the seconds after which a fault counts as a loop without end."""
    command = ['cargo', 'test', '--quiet', '--locked', '--workspace', *FEATURES]
    env = os.environ | variables | {'CARGO_TARGET_DIR': str(out / 'target')}
    if subprocess.run([*command, '--no-run'], cwd=ENGINE, env=env, stdout=sys.stderr).returncode:
        raise Stop('the tests do not build')
    began = time.time()
    if subprocess.run(command, cwd=ENGINE, env=env, stdout=sys.stderr).returncode:
        raise Stop('the tests fail without a fault')
    return max(20, math.ceil(SLOWER * (time.time() - began)))


def missed(faults):
    return sorted(name for name, (_, summary) in faults.items() if summary == 'MissedMutant')


def run(args):
    if not shutil.which('cargo-mutants'):
        raise Stop(f'{VERSION} is missing: cargo install --locked cargo-mutants@{VERSION.split()[1]}')
    version = subprocess.run(['cargo', 'mutants', '--version'], text=True, stdout=subprocess.PIPE).stdout.strip()
    if version != VERSION:
        raise Stop(f'this is {version}, not {VERSION}')
    out = pathlib.Path(tempfile.mkdtemp(prefix='engine-mutation-'))
    try:
        probe(out / 'probe')
        stages = stages_of(args.answers, out)
        host = subprocess.run(['rustc', '-vV'], cwd=ENGINE, text=True, stdout=subprocess.PIPE).stdout
        host = re.search(r'^host: (.*)$', host, re.M)[1].upper().replace('-', '_')
        settings = {'CARGO_PROFILE_DEV_OPT_LEVEL': '1', 'CARGO_PROFILE_DEV_DEBUG': '0'}
        if shutil.which('prlimit'):
            settings[f'CARGO_TARGET_{host}_RUNNER'] = f'prlimit --as={MEMORY}'
        # The tests of the whole workspace on every fault: the comparison finds what the engine does wrong. The
        # baseline of cargo-mutants runs those of a part only, so without_a_fault does it.
        options = ['--workspace', '--test-workspace', 'true', *FEATURES, '--baseline', 'skip', '--jobs', str(args.jobs)]
        chosen = ['--re', args.only] if args.only else []
        if args.part:
            k, n = map(int, args.part.split('/'))
            chosen += ['--shard', f'{k - 1}/{n}', '--sharding', 'round-robin']
        faults, after = {}, []
        for k, stage in enumerate(stages):
            began = time.time()
            if k:
                left = missed(faults)
                if not left:
                    break
                chosen = [f'--re=^{re.escape(name.split(" ", 1)[1])}$' for name in left]
            limit = without_a_fault(settings | stage, out)
            found = mutants(ENGINE, out / 'engine', *options, *chosen, '--timeout', str(limit), **settings, **stage)
            if k and sorted(found) != left:
                raise Stop('the second stage did not run on exactly what the first left')
            faults |= found
            after.append(time.time() - began)
    finally:
        shutil.rmtree(out, ignore_errors=True)
    count = collections.Counter(summary for _, summary in faults.values())
    left = missed(faults)
    print(f'Faults: {len(faults)}, cannot be built: {count["Unviable"]}, '
          f'noticed: {sum(count[s] for s in NOTICED)}, unnoticed: {len(left)}')
    print('Minutes: ' + ' + '.join(f'{seconds / 60:.1f}' for seconds in after))
    for name in left:
        print(UNNOTICED + name)
    print(COMPLETE)


def without_place(name):
    """A fault by its file and what it does: a line put in above it moves its place, not the fault."""
    return re.sub(r':\d+:\d+: ', ': ', name)


def parts_of(folder):
    """The counts and the faults left of all parts of one run."""
    total, left = collections.Counter(), []
    parts = sorted(pathlib.Path(folder).glob('part-*.txt'))
    for part in parts:
        lines = part.read_text(encoding='utf-8').splitlines()
        if not lines or lines[-1] != COMPLETE:
            raise Stop(f'{part.name} did not come to its end')
        for what, n in re.findall(r'([a-zA-Z ]+): (\d+)(?:, |$)', lines[0]):
            total[what] += int(n)
        left += [line.removeprefix(UNNOTICED) for line in lines if line.startswith(UNNOTICED)]
    if not parts:
        raise Stop(f'no part-*.txt in {folder}')
    return total, sorted(left)


def listed(folder, before):
    total, left = parts_of(folder)
    print(', '.join(f'{what}: {n}' for what, n in total.items()))
    known, new, old = None, [], []
    if before:
        known = collections.Counter(map(without_place, parts_of(before)[1]))
    for name in left:
        there = known is None or known[without_place(name)] > 0
        if known and there:
            known[without_place(name)] -= 1
        (old if there else new).append(name)
    for title, names in (('New since the last run', new), ('There before' if known is not None else 'Unnoticed', old)):
        if names or known is not None:
            print('\n'.join(['', f'{title}: {len(names)}', *(['```', *names, '```'] if names else [])]))


def main():
    parser = argparse.ArgumentParser(description='Faults built into the engine that nothing notices; README.md says how.')
    parser.add_argument('answers', nargs='?', help='what the model says, from engine/conformance/model.py')
    parser.add_argument('--part', metavar='K/N', help='part K of N of the faults, from 1/N to N/N')
    parser.add_argument('--jobs', type=int, default=2)
    parser.add_argument('--only', metavar='REGEX', help='only the faults whose name matches')
    parser.add_argument('--list', metavar='FOLDER', help='put the parts of a run in this folder together')
    parser.add_argument('--before', metavar='FOLDER', help='with --list: the parts of the run before')
    args = parser.parse_args()
    if bool(args.answers) == bool(args.list):
        parser.error('either a file of answers or --list')
    try:
        if args.list:
            listed(args.list, args.before)
        else:
            run(args)
    except Stop as stop:
        print(stop, file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
