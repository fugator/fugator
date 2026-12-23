"""sequences.py: every small sequence of steps, computed twice.

Not a rule and not part of the specification: a driver. It builds every sequence of the steps below up to a size and
writes each one twice: once as a (sequence …), and once without it, as a binding that keeps in which waiting step the
program stands and since when, written with let, if, prev and reset-when alone (rewritten). The model computes both, and
the driver looks for programs
  * whose effects differ in some tick,
  * that the checker lets through in one of the two versions only,
  * on which the model fails or stops.
A sequence that ends with two parts running at once stands beside two sequences side by side and a send in the tick in
which the second of them has ended.

What the rewriting does not know, such as state in a condition or a step that calls an operator, only the examples of
the rules show. The programs are split over the cores, each share in a process of its own (api.spread).
"""
import itertools

SIZE = 3             # steps per sequence
TICKS = 9
LENGTHS = ('0.0', '0.02')                                # in seconds; a tick of main takes 1/60, so one with nothing left over and one that ends between two ticks
ASKED = ('(= n 3)', '(< n 2)')                           # n counts the ticks from 0
COUNT = 'n (+ (prev n -1) 1)'
COUNTER = '(let [h (+ (prev h 0) 1)] h)'                 # state in a step: how many ticks the step lasts
STEPS = [('send',), *(('wait', t) for t in LENGTHS), ('wait-for', ASKED[0]), ('stay', '0.03', None), ('stay', '0.03', ASKED[0])]


def series(size):
    """Every way to write one step after the other with this many steps in all, those inside a step counted."""
    if size == 0:
        yield ()
    for first in range(1, size + 1):
        for step, rest in itertools.product(list(steps(first)), list(series(size - first))):
            yield (step,) + rest


def steps(size):
    """Every step with this many steps in all."""
    if size == 1:
        yield from STEPS
        return
    for part in series(size - 1):
        yield ('repeat', part)
        yield ('times', part)
        yield ('sequence', part)
        yield ('let', part)
        yield ('when', part)
    for first in range(1, size - 1):
        for one, other in itertools.product(list(series(first)), list(series(size - 1 - first))):
            yield ('if', one, other)
            yield ('ask', one, other)


def as_steps(part, names):
    """The steps as a sequence has them, each send with a number of its own from names."""
    return ' '.join(as_step(step, names) for step in part)


def as_step(step, names):
    kind, *parts = step
    if kind == 'send':
        return f'(send {next(names)} -> p)'
    if kind == 'stay':
        length, until = parts
        return f'(stay (send (+ {next(names)} {COUNTER}) -> p)' + (f' :for {length}' if length else '') + (f' :until {until}' if until else '') + ')'
    if kind in ('wait', 'wait-for'):
        return f'({kind} {parts[0]})'
    if kind == 'let':
        return f'(let [x n] {as_steps(parts[0], names)} (send (+ {next(names)} x) -> p))'
    if kind == 'when':
        return f'(when {ASKED[1]} (do {as_steps(parts[0], names)}))'
    if kind in ('if', 'ask'):
        asked = f'(wait-for {ASKED[0]} :timeout 0.03)' if kind == 'ask' else ASKED[1]
        return f'(if {asked} (do {as_steps(parts[0], names)}) (do {as_steps(parts[1], names)}))'
    return f"({'repeat :times 2' if kind == 'times' else kind} {as_steps(parts[0], names)})"


class Endless(Exception):
    """A repeat comes to the end of a round in the tick in which the round began (STEP-25)."""


class Rewriting:
    """The same steps without a sequence. A record At says in which waiting step the program stands, whether since this
    tick, since when, and what the name of the last let holds. What the steps do between two waiting steps is written
    out from each waiting step to the next ones, so a step behind an if stands there once per way."""
    def __init__(self, names):
        self.names, self.places, self.states, self.passing = names, {}, [], ()

    def numbered(self, part):
        """The steps as lists of their own, each with the numbers as_step gives it, so that each is told by its identity."""
        out = []
        for kind, *parts in part:
            inner = [self.numbered(p) if isinstance(p, tuple) else p for p in parts]
            if kind == 'times':
                inner = [inner[0], again(inner[0])]
            out.append([kind, *inner, next(self.names) if kind in ('send', 'stay', 'let') else None])
        return out

    def going(self, part, after):
        """What the steps do from a moment on, and after them: a function of the time since that moment and of the text
        that gives what the name holds."""
        if not part:
            return after
        step, on = part[0], self.going(part[1:], after)
        kind = step[0]
        if kind == 'send':
            return lambda since, x: f'(do (send {step[-1]} -> p) {on(since, x)})'
        if kind == 'let':
            return lambda since, x: self.going(step[1], lambda s, held: f'(do (send (+ {step[-1]} {held}) -> p) {on(s, held)})')(since, 'n')
        if kind == 'sequence':
            return self.going(step[1], on)
        if kind in ('repeat', 'times'):
            return self.rounds(step, 2 if kind == 'times' else None, on)
        if kind in ('when', 'if'):
            other = self.going(step[2], on) if kind == 'if' else on
            return lambda since, x: f'(if {ASKED[1]} {self.going(step[1], on)(since, x)} {other(since, x)})'
        if kind == 'ask':
            return lambda since, x: self.stands(step, None, ASKED[0], '0.03', self.going(step[1], on), self.going(step[2], on), since, x)
        if kind == 'stay':
            return lambda since, x: self.stands(step, f'(send (+ {step[-1]} {COUNTER}) -> p)', step[2], step[1], on, on, since, x)
        return lambda since, x: self.stands(step, None, *((step[1], None) if kind == 'wait-for' else (None, step[1])), on, on, since, x)

    def rounds(self, step, left, after):
        """A repeat with this many rounds to come, each with steps of its own; None for one without :times."""
        def around(since, x):
            if id(step) in self.passing:
                raise Endless
            if left == 0:
                return after(since, x)
            passing = self.passing
            self.passing = passing + (id(step),)
            try:
                return (self.going(step[1], around) if left is None else self.going(step[left], self.rounds(step, left - 1, after)))(since, x)
            finally:
                self.passing = passing
        return around

    def stands(self, step, body, until, length, answered, over, since, x):
        """The program stands in a waiting step from now on; what comes after it is written down when it first does."""
        if id(step) not in self.places:
            k = self.places[id(step)] = len(self.states)
            self.states.append(None)
            passing, self.passing = self.passing, ()     # what comes after it comes in a later tick
            after = 'v.x'
            on = '(with v :since t :new false)'
            if length:
                ends = over(f'(let [r (- t (seconds {length}))] (if (< r tick-dt) r tick-dt))', after)
                on = f'(let [d (seconds {length})] (if (< (+ (+ t t) tick-dt) (+ d d)) {on} {ends}))'
            if until:
                on = f"(if {until} {answered('(seconds 0)', after)} {on})"
            self.states[k], self.passing = (body or '(nothing)', on), passing
        return at(self.places[id(step)], 'true', since, x)

    def written(self, part, last):
        """The steps as an expression; last is what it gives, with a.step below 0 once they have ended."""
        first = self.going(self.numbered(part), lambda since, x: at(-1, 'false', '(seconds 0)', '0'))('(seconds 0)', '0')
        on, body = 'v', '(nothing)'
        for k, (does, goes_on) in enumerate(self.states):
            on = f'(if (= v.step {k}) {goes_on} {on})'
            body = f'(if (= a.step {k}) (reset-when a.new {does}) {body})'
        start = at(-2, 'false', '(seconds 0)', '0')
        return f'(let [a (let [v (prev a {start}) t (+ v.since tick-dt)] (if (= v.step -2) {first} {on}))] {body} {last})'


def again(part):
    """The same steps once more, told apart from the first."""
    return [[again(p) if isinstance(p, list) else p for p in step] for step in part]


def at(step, new, since, x):
    return f'(At :step {step} :new {new} :since {since} :x {x})'


def as_sequence(program):
    """The program of these steps, or of two parts at once and a send behind them."""
    names = itertools.count(1)
    if len(program) == 1:
        return f'(let [{COUNT}] (sequence {as_steps(program[0], names)}))'
    one, other = (f'(do {as_steps(part, names)})' for part in program)
    return f'(let [{COUNT}] (sequence (together {one} {other}) (send 0 -> p)))'


def rewritten(program):
    """The same program without a sequence."""
    names, head = itertools.count(1), '(defrecord At (step Int) (new Bool) (since Duration) (x Int))\n'
    if len(program) == 1:
        return head + f"(let [{COUNT}] {Rewriting(names).written(program[0], '(nothing)')})"
    one, other = (Rewriting(names).written(part, '(= a.step -1)') for part in program)
    return head + f'(let [{COUNT} one {one} other {other} both (and one other)] (when (and both (not (prev both false))) (send 0 -> p)))'


def all_programs():
    for size in range(1, SIZE + 1):
        yield from ((part,) for part in series(size))
    for first in range(1, SIZE - 1):
        for other in range(1, SIZE - first):
            yield from itertools.product(list(series(first)), list(series(other)))


def outcome(api, text):
    """What checker and model say to a program: its errors, the question it stops at, or its effects in each tick."""
    findings, undetermined = api.check_text(text)
    errors = sorted({f.code for f in findings if api.is_error(f)})
    if errors:
        return 'error', errors
    if undetermined:
        return 'open', undetermined[0].split(':')[0]
    try:
        return 'determined', [[api.show_effect(e) for e in effects] for _, effects in api.run_ticks(api.read(text), TICKS)]
    except api.Unspecified as stop:
        return 'open', stop.question


def compare(api, programs):
    """What run reports of these programs, each given with its place among all."""
    counts, found = {'endless': 0, 'determined': 0}, []
    for place, program in programs:
        text = as_sequence(program)
        try:
            said, seen = outcome(api, text)
            try:
                there = outcome(api, rewritten(program))
            except Endless:
                there = 'error', ['E-ABLAUF-02']
            if (said, seen) != there or there[0] == 'open':
                found.append((place, f'{text} gives {seen}, rewritten {there[1]}'))
            counts['determined' if there[0] == 'determined' else 'endless'] += 1
        except Exception as e:                           # noqa: BLE001
            found.append((place, f'{type(e).__name__} at {text}: {e}'))
    return counts, found


def verdicts(api):
    """Every sequence with what the model says to it; `risk` compares these between two states of the model."""
    if 'sequence' not in api.CORE_FORMS:                 # a model without sequences, such as the base of the change that adds them
        return
    for part in api.spread(judge, list(all_programs())):
        yield from part


def judge(api, programs):
    return [(as_sequence(program), outcome(api, as_sequence(program))) for program in programs]


def run(api):
    counts, found = {'endless': 0, 'determined': 0}, []
    programs = list(enumerate(all_programs()))
    for part_counts, part_found in api.spread(compare, programs):
        counts = {kind: n + part_counts[kind] for kind, n in counts.items()}
        found += part_found
    yield 'ok', (f'{len(programs)} sequences up to {SIZE} steps, {TICKS} ticks each, beside the same steps without a sequence: '
                 f'{counts["determined"]} with their effects, {counts["endless"]} with a repeat that comes round in one tick')
    for _, text in sorted(found)[:12]:
        yield 'FOUND', text
    if len(found) > 12:
        yield 'FOUND', f'and {len(found) - 12} more'
