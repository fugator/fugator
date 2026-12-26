"""states.py: every small automaton, computed twice.

Not a rule and not part of the specification: a driver. It builds every states over two states whose lines come from
the lists below, up to a number of lines, and writes each one twice: once with the form, and once without it, as a
binding that keeps the state, its time, the events that wait and the last time of each state, written with let, if,
prev and fold alone (rewritten). The model computes both, and the driver looks for programs
  * whose state or whose time of the state differs in some tick,
  * that the checker lets through in one of the two versions only,
  * on which the model fails or stops.
The events come from another island, in some ticks two of them.

What the rewriting does not know, such as state behind :when, names that a pattern binds or a states in a body that
pauses, only the examples of the rules show. The programs are split over the cores, each share in a process of its own
(api.spread).
"""
import itertools

SIZE = 2             # lines per automaton
TICKS = 9
GROUPS = ('_', '(A)', '(B)')
AIMS = ('to (A)', 'to (B)', 'back-to (A)', 'back-to (B)')
CONDITIONS = (                                           # what :on binds, the seconds behind :after, what stands behind :when; n counts the ticks from 0
    ('e', None, '(= e 1)'), (None, '0.02', None), (None, None, '(or (= n 3) (>= (state-time) (seconds 0.05)))'))
HEAD = '''(defrecord Seen (state Int) (time Duration))
(defisland pult :tick 60 :out [(op (Events Int))]
  (let [n (+ (prev n 0) 1)]
    (when (= n 7) (send 2 -> op))
    (when (or (= n 1) (or (= n 3) (< 5 n))) (send 1 -> op))
    (when (or (= n 3) (= n 4)) (send 1 -> op))))
'''                                                      # in the ticks of main from 0 on: 1 in 1, 1 and 1 in 3, 1 in 4, 1 in 6, 2 and 1 in 7, 1 in 8


def all_programs():
    for size in range(1, SIZE + 1):
        yield from itertools.product(itertools.product(GROUPS, AIMS, CONDITIONS), repeat=size)


def as_states(lines):
    """The automaton of these lines; lines behind one another with one pattern stand in one group."""
    groups = ' '.join(f"({pattern} {' '.join(as_line(aim, *condition) for _, aim, condition in same)})"
                      for pattern, same in itertools.groupby(lines, key=lambda line: line[0]))
    return (f'{HEAD}(defenum Z (A) (B))\n'
            f'(let [n (+ (prev n -1) 1) z (states (A) :events (port pult op) {groups})]\n'
            f'  (Seen :state (match z ((A) 0) ((B) 1)) :time (state-time z)))')


def as_line(aim, on, after, when):
    behind = zip((':on', ':after', ':when'), (on, after, when))
    return f"({aim} {' '.join(f'{word} {x}' for word, x in behind if x is not None)})"


def rewritten(lines):
    """The same program without a states. In a record Held, a and b hold the time of each state in the last tick in
    which it held, moved says whether the state has changed in this tick, and later holds the events that wait."""
    by_event, still = 'g', 'g'
    for pattern, aim, (on, after, when) in reversed(lines):
        head, name = aim.split()
        state, last = {'(A)': (0, 'v.a'), '(B)': (1, 'v.b')}[name]
        true = [] if pattern == '_' else [f"(= g.state {'(A) (B)'.split().index(pattern)})"]
        if when is not None:
            true.append(when.replace('(state-time)', 'time'))
        time = '(seconds 0)'
        if head == 'back-to':
            true += [f'(not (= g.state {state}))', f'(is {last} Some)']
            time = f'(match {last} ((Some x) (+ x tick-dt)) ((None) (seconds 0)))'
        elif on is None and after is None:
            true.append(f'(not (= g.state {state}))')
        if after is not None:
            true.append(f'(>= (+ (+ g.time g.time) tick-dt) (+ (seconds {after}) (seconds {after})))')
            if head == 'to':
                time = f'(let [r (- g.time (seconds {after}))] (if (< r tick-dt) r tick-dt))'
        moves = f'(with g :state {state} :time {time} :moved true)'
        if on is not None:
            by_event = f'(if {both(true)} {moves} {by_event})'
        else:
            still = f'(if {both(true)} {moves} {still})'
    return f'''{HEAD}(defrecord Held (state Int) (time Duration) (a (Option Duration)) (b (Option Duration)) (moved Bool) (later (List Int)))
(let [n (+ (prev n -1) 1)
      m (let [v (prev m (Held :state 0 :time (seconds 0) :a (None) :b (None) :moved false :later (list Int)))
              events (fold v.later (port pult op) (fn [all e] (append all (list e))))
              g (fold (with v :time (+ v.time tick-dt) :moved false :later (list Int)) events
                  (fn [g e] (if g.moved (with g :later (append g.later (list e))) {by_event})))
              time (if (< g.time (seconds 0)) (seconds 0) g.time)
              w (if (= n 0) (with v :later (list Int)) (if g.moved g {still}))]
          (with w :a (if (= w.state 0) (Some w.time) v.a) :b (if (= w.state 1) (Some w.time) v.b)))]
  (Seen :state m.state :time (if (< m.time (seconds 0)) (seconds 0) m.time)))'''


def both(conditions):
    """All of them, as one expression."""
    *rest, last = conditions or ['true']
    for c in reversed(rest):
        last = f'(and {c} {last})'
    return last


def outcome(api, text):
    """What checker and model say to a program: its errors, the question it stops at, or its value in each tick."""
    findings, undetermined = api.check_text(text)
    errors = sorted({f.code for f in findings if api.is_error(f)})
    if errors:
        return 'error', errors
    if undetermined:
        return 'open', undetermined[0].split(':')[0]
    try:
        return 'determined', [api.show_value(value) for value, _ in api.run_ticks(api.read(text), TICKS)]
    except api.Unspecified as stop:
        return 'open', stop.question


def compare(api, programs):
    """What run reports of these programs, each given with its place among all."""
    found = []
    for place, program in programs:
        text = as_states(program)
        try:
            (said, seen), there = outcome(api, text), outcome(api, rewritten(program))
            if (said, seen) != there or said != 'determined':
                found.append((place, f'{text} gives {seen}, rewritten {there[1]}'))
        except Exception as e:                           # noqa: BLE001
            found.append((place, f'{type(e).__name__} at {text}: {e}'))
    return found


def verdicts(api):
    """Every automaton with what the model says to it; `risk` compares these between two states of the model."""
    if 'states' not in api.CORE_FORMS:                   # a model without states, such as the base of the change that adds them
        return
    for part in api.spread(judge, list(all_programs())):
        yield from part


def judge(api, programs):
    return [(as_states(program), outcome(api, as_states(program))) for program in programs]


def run(api):
    programs = list(enumerate(all_programs()))
    found = [entry for part in api.spread(compare, programs) for entry in part]
    yield 'ok', f'{len(programs)} automata up to {SIZE} lines, {TICKS} ticks each, beside the same ones without a states'
    for _, text in sorted(found)[:12]:
        yield 'FOUND', text.replace('\n', ' ')
    if len(found) > 12:
        yield 'FOUND', f'and {len(found) - 12} more'
