"""model.py: what the model says to every program the engine is compared on.

    python engine/conformance/model.py CHECKOUT [SOURCE ...] > verdicts.jsonl

CHECKOUT is a checkout of this repository at the commit engine/spec-commit names (ADR-0054 sentence 8). The
script loads the model of that checkout and asks it about every program of ADR-0054 sentence 1: every example in
Fuga with attributes that `check` runs, every small program of model/drivers/small.py and every file of the corpus
as model/drivers/korpus.py reads it, with the modules it reaches, as one block. SOURCE limits it to some of them: examples,
small, korpus.

It writes one JSON array per program, in a fixed order:

    [source, case, program or null, ticks, size, verdict]

where program is null when it is the case itself, size is [width, height] where an example names one, [] for
an example that names none and null for a program of a driver (the model tells these apart, RASTER-17), and
the verdict is one of

    ["values", findings, values]             the model gives values; the examples add a fourth entry,
    ["values", findings, values, effects]    the effects of each tick
    ["error", findings]                      the checker reports an error
    ["open", question, findings]             the model is not determined: it stops at a box or an open question
    ["crash", text]                          the model itself failed on the program

findings is a list of [code, line], values a list of what the model shows of the value of each tick, effects a
list per tick of what it shows of each effect. Values and effects are shown as the model shows them (show_value,
show_effect); a Float so shown reads back to the same 32 bits. The small programs and the corpus show no effects
(ADR-0057, "Folgen"), so for them none are compared.

Nothing here judges: the script only asks the model, the way spec.py verdicts and the drivers do, and keeps the
line of each finding, which spec.py verdicts leaves out. A file of the corpus is asked as the program its block
writes, with every finding at its line in that block; korpus.py then counts a finding of a reached file for the
file it reads (ADR-0075), which is how that driver reports, not what the model says to the program. It runs the programs on all cores, each share in a process of its own.
"""
import json
import multiprocessing
import os
import runpy
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

SOURCES = ('examples', 'small', 'korpus')
SHARE = 2000                    # programs per share of the work

model = None                    # in each process: the loaded model of the checkout (Model)


class Model:
    """The model of a checkout, loaded once per process, with what its drivers know about programs."""

    def __init__(self, checkout):
        checkout = Path(checkout).resolve()
        sys.path.insert(0, str(checkout / 'model'))
        import spec                                    # noqa: PLC0415 (spec.py of the checkout, not of this tree)
        self.spec = spec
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
        with the size it names or, without one, with (); a program of a driver with none (RASTER-17)."""
        size = tuple(size) if size else None
        ns, found = self.ns, []
        try:
            if source == 'small':
                return self.judge_small(text)
            program = self.block(text)
            sized = self.spec.sized
            # an example names its size or gives (); the corpus driver gives none, as every driver (RASTER-17)
            given = sized(ns['check_text'], size) if source == 'examples' else ()
            findings, undetermined = ns['check_text'](program, *given)
            found = [[f.code, f.line] for f in findings]
            if any(ns['is_error'](f) for f in findings):
                return ['error', found]
            if undetermined:
                return ['open', undetermined[0].split(':')[0], found]
            if source == 'korpus':                     # as korpus.py runs a file: values only
                seen = [(v, []) for v in ns['run_program'](ns['read'](program), ticks)]
            else:                                      # as spec.py verdicts runs an example
                session = ns.get('run_session')
                seen = (session(program, ticks, *sized(session, size)) if session else
                        ns['run_ticks'](ns['read'](program), ticks, *sized(ns['run_ticks'], size)))
            out = ['values', found, [ns['show_value'](v) for v, _ in seen]]
            if source == 'examples':
                out.append([[ns['show_effect'](e) for e in effects] for _, effects in seen])
            return out
        except ns['Unspecified'] as stop:
            return ['open', stop.question, found]
        except Exception as e:                         # noqa: BLE001 (the model failed; the comparison says so)
            return ['crash', f'{type(e).__name__}: {e}']

    def judge_small(self, text):
        """A small program, as small.py checks and runs it: the plain text, four ticks, values only."""
        api, ns = self.api, self.ns
        findings, undetermined = api.check_text(text)
        found = [[f.code, f.line] for f in findings]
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

    def cases(self, sources):
        """(source, case, program or None, ticks, size) for every program, in a fixed order; size as in a line."""
        spec, ns = self.spec, self.ns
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
    return [model.judge(source, program or case, ticks, size) for source, case, program, ticks, size in share]


def main(argv):
    if len(argv) < 2 or not Path(argv[1]).is_dir() or any(a not in SOURCES for a in argv[2:]):
        print(__doc__, file=sys.stderr)
        return 2
    checkout, sources = argv[1], argv[2:] or SOURCES
    start(checkout)
    cases = list(model.cases(sources))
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
