---
type: chapter
title: "Zustände"
status: draft
date: 2026-12-24
needs:
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[40-state]]"
  - "[[44-every-when]]"
  - "[[48-for-each]]"
  - "[[50-fn]]"
  - "[[52-defop]]"
  - "[[53-purity]]"
  - "[[54-types]]"
  - "[[56-records]]"
  - "[[58-match]]"
  - "[[60-islands]]"
  - "[[61-ports]]"
  - "[[62-effects]]"
  - "[[66-gpu]]"
  - "[[69-swap]]"
  - "[[71-incremental]]"
  - "[[73-library]]"
  - "[[74-time]]"
  - "[[83-state-operators]]"
  - "[[88-failure]]"
  - "[[91-sequences]]"
---
# Zustände

Eine Installation ist in jedem Augenblick in einem von wenigen Zuständen: zu, ruhig, sie lockt, jemand ist da. Ein `states` zählt sie auf und sagt zu jedem, wohin es von dort geht und wodurch; jede Zeile ist ein Pfeil im Diagramm. Sein Wert ist der Zustand, der gerade gilt, und der Rest des Programms leitet Licht, Bild und Ton daraus ab. Das Kapitel bringt die Regeln des Pakets „Zustände und Timeline“ ([[ADR-0145]]) zu den Zuständen; die zur Timeline stehen in [[95-timeline]]. Hier das Foyer aus `03-foyer` mit kurzen Zeiten: Zwei Ticks nach dem Öffnen ist jemand da, bleibt drei Ticks und geht:

```fuga clean value="zu","ruhig","ruhig","aktiv","aktiv","aktiv","aktiv","aktiv","ruhig","ruhig","ruhig","lockt","lockt"
(defenum Modus (Zu) (Ruhig) (Locken) (Aktiv))
(let [n     (+ (prev n -1) 1)
      offen (>= n 1)
      leute (if (and (>= n 3) (< n 6)) 1 0)
      modus (states (Zu)
              (_        (to (Zu) :when (not offen)))
              ((Zu)     (to (Ruhig) :when offen))
              ((Ruhig)  (to (Aktiv) :when (> leute 0)) (to (Locken) :after 0.05))
              ((Locken) (to (Aktiv) :when (> leute 0)) (to (Ruhig) :after 0.1))
              ((Aktiv)  (to (Ruhig) :when (> (time-true (= leute 0)) (seconds 0.02)))))]
  (match modus ((Zu) "zu") ((Ruhig) "ruhig") ((Locken) "lockt") ((Aktiv) "aktiv")))
```

Ein `states` hat einen Zustand für den Anfang und dann Gruppen; eine Gruppe ist ein Muster und die Zeilen für die Zustände, auf die es passt:

| Zeile | wann sie zutrifft | Regeln |
| --- | --- | --- |
| `(to ziel :on m)` | ein Event hinter `:events` passt auf `m` | [[STATES-08]] |
| `(to ziel :after t)` | der Zustand gilt seit t Sekunden | [[STATES-10]] |
| `(to ziel :when c)` | `c` ist wahr | [[STATES-06]] |
| `(back-to m …)` | wie `to`; das Ziel ist der letzte Zustand, auf den `m` passte | [[STATES-19]] |

`:when` darf auch neben `:on` und neben `:after` stehen; dann muss beides zutreffen.

## Die Form und die Schreibweise

`states_parts` zerlegt ein `states`, `line_parts` eine Zeile. Was darin nicht so geschrieben ist, wie es sein muss, meldet der Prüfer als `E-FORM-03` in der Zeile, in der es steht ([[FORM-01]]).

```python
LINE_WORDS = (':on', ':after', ':when')


@dataclass(frozen=True)
class Line:
    """A line of a group: its form, its head to or back-to, the target or the pattern of the target, and what stands
    behind it by its word."""
    node: object
    head: str
    aim: object
    behind: dict


def line_parts(node):
    """The Line of a form (to ziel :on m :when c), or None where it is not written as one (STATES-02, STATES-07)."""
    if not (is_call(node) and isinstance(node.items[0], Atom) and node.items[0].text in ('to', 'back-to')):
        return None
    words, values = node.items[2::2], node.items[3::2]
    behind = {w.text: v for w, v in zip(words, values) if is_keyword(w) and w.text in LINE_WORDS}
    if not len(words) == len(values) == len(behind) or not behind or ':on' in behind and ':after' in behind:
        return None
    return Line(node, node.items[0].text, node.items[1], behind)


@dataclass(frozen=True)
class Group:
    """A group: its form, its pattern and its lines."""
    node: object
    pattern: object
    lines: tuple


def states_parts(node):
    """(the start, the expression behind :events or None, the groups) of a states that is written as it must be."""
    rest = node.items[2:]
    events = rest[1] if is_events(rest) else None
    return node.items[1], events, [Group(g, g.items[0], tuple(line_parts(n) for n in g.items[1:])) for g in rest[2 if is_events(rest) else 0:]]


def is_events(rest):
    return bool(rest) and is_keyword(rest[0]) and rest[0].text == ':events'


def miswritten(node):
    """(the form, what is wrong) for each part of a states that is not written as it must be; the first that is found
    on each way down."""
    rest = node.items[2:]
    groups = rest[2:] if is_events(rest) else rest
    if len(node.items) < 3 or not groups:
        return [(node, 'states ist nicht als (states start :events e (muster zeile …) …) geschrieben')]
    out = []
    for g in groups:
        if not (isinstance(g, Seq) and g.open == '(' and len(g.items) > 1):
            out.append((g, f'{text_of(g)} ist keine Gruppe (muster zeile …)'))
            continue
        for n in g.items[1:]:
            line = line_parts(n)
            if line is None:
                out.append((n, f'{text_of(n)} ist keine Zeile (to ziel …) oder (back-to muster …) mit :on, :after oder :when'))
            elif ':on' in line.behind and not is_events(rest):
                out.append((n, f'{text_of(n)} wartet auf ein Event, und hinter states steht kein :events'))    # STATES-27
    return out
```

![[STATES-01]]

![[STATES-02]]

![[STATES-07]]

![[STATES-27]]

Ein Muster bindet seine Namen wie das eines `match` ([[MATCH-02]]): das der Gruppe an der Gruppe, das hinter `:on` an der Zeile, das hinter `back-to` an dem Muster selbst.

```python
def pattern_frame(place, pattern, facts):
    """The names a pattern binds at this place, noted as the scanner of match notes them."""
    names = pattern_names(pattern)
    frame = Frame([bound_as(n, place, i) for i, n in enumerate(names)], len(names))
    facts.bindings.extend(frame.bindings)
    note_literals(pattern, facts)
    note_twice(names, facts)
    return frame


def matched_in_states(b, facts):
    """Where the value comes from that a pattern of a states matches: that of a group from its cell, as with a prev, that
    behind :on from what stands behind :events (RESET-05, EVERY-15)."""
    for node in facts.notes.get('states', []):
        start, events, groups = states_parts(node)
        if any(b.place == group.node.path for group in groups):
            return []
        if any(b.place == line.node.path for group in groups for line in group.lines):
            return [events.path]
    return None


MATCHED.append(matched_in_states)


def as_in_a_match(pattern, got, place, t):
    """The type of a pattern (pattern_type in 58-match)."""
    pattern_type(pattern, got, place, iter(range(len(pattern_names(pattern)))), t)
```

![[STATES-09]]

## Der Wert

```python
@typer('states')
def type_states(node, t):
    """The start and each target have one type, that of the states, and it is an enum (STATES-04) without a function
    in it, for a cell holds it (FN-27)."""
    start, events, groups = states_parts(node)
    value, sent, fits = type_of(start, t), t.var(node.line), True
    bringing, perhaps = [], []                            # the states that bring a function, and those whose type is still open

    def look_for_a_function(state, typ):
        """Before the type of this state meets those of the others; a case without a payload brings nothing."""
        if has_function(typ):
            bringing.append(state)
        elif open_vars(typ) and not (is_call(state) and len(state.items) == 1):
            perhaps.append(state)
    look_for_a_function(start, value)
    if events is not None:
        t.expect(Con('Events', (sent,)), type_of(events, t), events, 'was hinter :events steht')
    for group in groups:
        as_in_a_match(group.pattern, value, group.node.path, t)
        for line in group.lines:
            if ':on' in line.behind:
                as_in_a_match(line.behind[':on'], sent, line.node.path, t)
            if line.head == 'back-to':
                as_in_a_match(line.aim, value, line.aim.path, t)
            else:
                aim = type_of(line.aim, t)
                look_for_a_function(line.aim, aim)
                fits = t.expect(value, aim, line.aim, 'die Zustände des states') and fits
            if ':after' in line.behind:
                t.expect(FLOAT, type_of(line.behind[':after'], t), line.behind[':after'], 'die Zeit hinter :after')
            if ':when' in line.behind:
                t.expect(BOOL, type_of(line.behind[':when'], t), line.behind[':when'], 'die Bedingung hinter :when')

    def enum():
        if cases_of(seen(value, t), t) is None and seen(value, t) != ANY:
            t.report('E-TYP-09', start.line, f'die Zustände des states: {show_type(seen(value, t))} ist kein Enum')

    def no_function_held():
        for state in bringing or perhaps or [start]:
            t.report('E-FUNKTION-02', t.origin(state).line, f'die Zustände des states: in {show_type(seen(value, t))} steckt eine Funktion')
        t.give_up(value)
    t.known(value, enum)
    t.soon(no_function_held, lambda: cases_of(seen(value, t), t) is not None and has_function(value))
    return value if fits else ANY                         # where they do not fit, only that (TYPE-25)
```

![[STATES-03]]

![[STATES-04]]

![[STATES-35]]

![[NR-245]]

![[STATES-26]]

![[STATES-25]]

## Ein Tick

Ein `states` hält den Zustand, der gilt, wie lange schon, die Events, die warten ([[STATES-13]]), und die Zustände, die vorher galten, für die Zeilen `back-to`. In jedem Tick rechnet zuerst, was hinter den Zeilen des Zustands steht, der gilt (`ask`). Dann zählen die Events, eines nach dem anderen, bis eines den Zustand wechselt (`by_event`), sonst die Zeilen ohne `:on` ([[STATES-12]]). Danach rechnet, was hinter den Zeilen des Zustands steht, der neu gilt ([[STATES-30]]). Die Wirkungen, die dabei geschehen, folgen dem Text ([[EFFECT-14]]).

```python
IN_STATE = '(states)'     # the cell of a states: what it holds
STATE_TIME = '(state-time)'    # the name under which a :when finds the time of the state that holds; no program can bind it


@dataclass(frozen=True)
class Holds:
    """What a states holds: the state, for how long, in units of show time, the events that wait, (state, time) of the
    states that held, the last one first, of those that every pattern fits alike only the last (STATES-19), and what is left
    of a gap for the lines of a state that began in the tick before (LAG-16)."""
    state: object
    time: int
    waiting: tuple = ()
    past: tuple = ()
    owed: int = field(default=None, repr=False)

    def settled(self, taken, lasts):
        """The same, with each state as taken gives it and only the events that last."""
        return Holds(taken(self.state), self.time, tuple(filter(lasts, self.waiting)), tuple((taken(s), t) for s, t in self.past), self.owed)


KEEPERS[Holds] = lambda held: (held.state, held.waiting, held.past), Holds.settled


def brings_events(value):
    """Is the value events, or does it hold some?"""
    return isinstance(value, Events) or any(brings_events(v) for v in values_held(value))


def alike(a, b):
    """Does every pattern that fits one of these values fit the other? Then they are the same case, all the way down."""
    return not isinstance(a, Case) or a.name == b.name and all(alike(x, y) for x, y in zip(a.payload, b.payload))


@form('states')
def eval_states(node, env, run):
    top_level_runs(run)                                   # a line does not compute in every tick, but the context around does (STATES-18)
    return Tick(node, env, run).value()


class Tick:
    """One tick of a states."""
    def __init__(self, node, env, run):
        self.node, self.env, self.run, self.lapse = node, env, run, lapse(node.path, run)
        self.dt = self.lapse.whole                        # at most so long ago a time was over that ends in this tick (STATES-15)
        self.start, self.events, self.groups = states_parts(node)
        self.said, self.asked = [], set()                 # (the place of an expression, its effects); the groups asked in this tick

    def value(self):
        run, cell, effects = self.run, (self.node.path, IN_STATE), len(self.run.effects)
        came = () if self.events is None else self.compute(self.events, self.env, run)
        new = () if isinstance(came, NoValue) else tuple(came)       # STATES-32
        if cell in run.cells:
            was = run.cells[cell]
            if brings_events(was.state):                  # where the checker did not see them, as behind a type variable (STATES-35)
                not_modelled('signatures', f'der Zustand {show_value(was.state)} des states in Zeile {self.node.line} trägt Events aus einem früheren Tick')
            if was.owed:                                  # LAG-16
                self.dt += was.owed
            now = self.goes_on(Holds(was.state, was.time + self.lapse.whole, was.waiting + new, was.past))
        else:                                             # the first tick: the events in it are used up (STATES-05)
            now = Holds(*all_of([self.compute(self.start, self.env, run)]), 0)    # STATES-33
            self.ask(now)
        state = from_cell(into_cell(now.state, run.cells[cell].state if cell in run.cells else None, run))    # FINITE-28
        run.fresh[cell] = Holds(state, now.time, tuple(e for e in now.waiting if GUARD['lasts'](e, run)),     # FINITE-27
                                ((state, now.time), *[p for p in now.past if not alike(p[0], state)]), now.owed)
        run.effects[effects:] = [effect for place, said in sorted(self.said, key=lambda s: s[0]) for effect in said]
        return now.state

    def compute(self, e, env, run):
        before = len(run.effects)
        v = tried(evaluate, e, env, run)
        self.said.append((e.path, run.effects[before:]))
        return v

    def goes_on(self, holds):
        """What the states holds after this tick, from what it would hold if no line were true."""
        asked = self.ask(holds)                     # STATES-30
        for k, event in enumerate(holds.waiting):
            to = self.by_event(event, holds)
            if to is not None:
                return replace(to, waiting=holds.waiting[k + 1:])    # STATES-13
        for line, length, true, env in asked:
            if true and (length is None or runs_out(length, holds.time, self.lapse.beat)):
                to = self.leads(line, holds, 0 if length is None else min(holds.time - length, self.dt), env)    # STATES-15
                if to is not None:
                    return to
        return replace(holds, waiting=())

    def by_event(self, event, holds):
        """Where the first line leads that this event makes true, or None."""
        for group in self.fitting(holds.state):
            for line in [line for line in group.lines if ':on' in line.behind]:
                got = matched(line.behind[':on'], event)
                if got is not None:
                    env = naming(line.behind[':on'], got, line.node.path, self.inside(group, holds, self.run))
                    if ':when' not in line.behind or self.compute(line.behind[':when'], env, self.run) is True:
                        to = self.leads(line, holds, 0, env)
                        if to is not None:
                            return to
        return None

    def leads(self, line, holds, time, env):
        """What the states holds behind a line that is true, with this time in the new state; None where the line does
        not count (STATES-16, STATES-19, STATES-31)."""
        if line.head == 'back-to':
            last = next((p for p in holds.past if matched(line.aim, p[0]) is not None), None)
            if last is None or matched(line.aim, holds.state) is not None:
                return None
            state, time, owed = last[0], last[1] + self.lapse.beat, None    # LAG-15
        else:
            state, owed = self.compute(line.aim, env, self.run), still_owed(time, self.lapse.beat)
            if isinstance(state, NoValue) or state == holds.state and not {':on', ':after'} & set(line.behind):
                return None
        to = Holds(state, time, past=holds.past, owed=owed)
        self.ask(to, line.head == 'back-to')
        return to

    def ask(self, holds, goes_on=True):
        """What stands behind the lines without :on of each group that fits this state, computed once in a tick; the
        state in it goes on or begins anew (STATES-18)."""
        out = []
        for group in self.fitting(holds.state):
            if group.node.path in self.asked:
                continue
            self.asked.add(group.node.path)
            run = self.run if goes_on else begun(group.node.path, self.run)
            env = self.inside(group, holds, run)
            for line in [line for line in group.lines if ':on' not in line.behind]:
                after, when = [self.compute(line.behind[w], env, run) if w in line.behind else None for w in (':after', ':when')]
                lacks = isinstance(after, NoValue) or isinstance(when, NoValue)      # STATES-31
                out.append((line, None if after is None or lacks else duration_of_float(after).units, not lacks and when is not False, env))
        return out

    def fitting(self, state):
        return [group for group in self.groups if matched(group.pattern, state) is not None]

    def inside(self, group, holds, run):
        """What stands in a group sees the names of its pattern, each with a cell that a prev on it reads (PREV-02,
        FINITE-16), and the time of the state that holds."""
        env = naming(group.pattern, matched(group.pattern, holds.state), group.node.path, self.env)
        for name in pattern_names(group.pattern):
            env.values[name.text] = kept_in((group.node.path, name.text), env.values[name.text], run)
        env.values[STATE_TIME] = holds.time
        return env


def naming(pattern, got, place, env):
    """These names with those a pattern binds at this place."""
    inner = Env(dict(env.values), dict(env.places))
    for name, w in zip(pattern_names(pattern), got):
        inner.values[name.text] = w
        inner.places[name.text] = place
    return inner


def way_in_states(node, k, facts):
    """Without start a states has no value; what lacks anywhere else in it only leaves its state as it is."""
    return ([node.path] if k == 1 else [], [node.path], []) if noted(node, 'states', facts) else None


WAYS.append(way_in_states)
CELLS.append(lambda facts: [(node, 'der Zustand eines states') for node in facts.notes.get('states', [])])    # STATES-05
AT_TICK_DT.append(lambda facts: facts.notes.get('states', []))                        # it counts how long its state holds
```

![[STATES-05]]

![[STATES-06]]

![[STATES-08]]

![[STATES-10]]

![[STATES-11]]

![[STATES-12]]

![[STATES-13]]

![[STATES-14]]

![[STATES-15]]

![[STATES-16]]

![[STATES-17]]

![[STATES-30]]

![[STATES-18]]

![[STATES-19]]

## Die Zeit eines Zustands

`(state-time)` findet die Zeit unter einem Namen, den kein Programm bindet; `(state-time x)` liest sie aus der Zelle des `states`, an das ein `let` den Namen `x` bindet. Welche Bindung das ist, sagt der Prüfer dem Lauf (`TYPED` in [[20-expressions]]).

```python
library_calls('state-time')
IN_NO_MODULE.append('state-time')


def named_states(node, facts):
    """The binding of x in a (state-time x) if a let binds x to a states; else None."""
    b = next((u.binding for u in facts.uses if u.path == node.items[1].path), None) if is_name(node.items[1]) else None
    return b if b and any(let_binding(s.path, facts) is b for s in facts.notes.get('states', [])) else None


@functools.lru_cache(maxsize=32)
def timed_states(trees):
    """For the run: ('state-time', the place of a (state-time x)) -> which binding of its let x is."""
    facts = facts_of(trees)
    named = [n for n in facts.notes.get('forms', []) if n.items[0].text == 'state-time' and len(n.items) == 2]
    return {('state-time', n.path): b.index for n in named for b in [named_states(n, facts)] if b}


TYPED.append(timed_states)


@typer('state-time')
def type_state_time(node, t):
    t.give_up(*[type_of(e, t) for e in node.items[1:]])
    return DURATION


@form('state-time')
def eval_state_time(node, env, run):
    """The time of the state that holds here, or of that of x (STATES-20, STATES-21), never below zero (STATES-29)."""
    if len(node.items) == 1:
        return time_counted(Duration, max(0, env.values[STATE_TIME]))      # TIME-49
    evaluate(node.items[1], env, run)                     # it needs x (FAIL-02)
    at = env.places[node.items[1].text] + (1, 2 * run.types[('state-time', written(node.path))] + 1)
    return time_counted(Duration, max(0, run.fresh[(at, IN_STATE)].time))


READING.append('state-time')                              # what stands does not know it by a name (INCR-09)
```

![[STATES-20]]

![[STATES-21]]

![[STATES-22]]

![[NR-244]]

![[STATES-34]]

![[STATES-29]]

## Wenn ein Wert fehlt

Eine Bedingung kann scheitern, und beim Schreiben steht an ihrer Stelle oft noch ein Loch ([[88-failure]]). Ein `states` braucht nur seinen `start`; was sonst in ihm fehlt, hält es nicht an. Der Hinweis auf eine Stelle, die scheitern kann ([[FAIL-37]]), nennt den Zustand trotzdem, denn er bleibt dann womöglich, wo er wechseln sollte (`way_in_states`).

![[STATES-31]]

![[STATES-32]]

![[STATES-33]]

## Ein Zustand ohne Weg

![[STATES-23]]

## Beim Swap

Der Zustand eines `states` ist eine Zelle wie jede andere, und ein Swap findet sie über ihre Bindung ([[SWAP-18]]); ein neuer Pfeil ändert an ihr nichts. Was hinter den Zeilen steht, ordnet der Swap wie Zustand in den Zweigen eines `match` ([[SWAP-19]]). Wohin ein `back-to` führt, sagt der Zustand selbst; eine Zeile, die ein Swap dazubringt, weiß es darum auch ([[STATES-19]]).

![[STATES-28]]

## Auf der GPU

![[STATES-24]]

## Muster für die kleinen Programme

Beide Muster geben einen `Bool`, damit sie in jedem anderen stehen können; so prüfen die Treiber die Zusagen auch an einem Automaten.

```small top 4
(defenum Weg (Hier) (Dort))
(is (states (Hier) ((Hier) (to (Dort) :when {})) ((Dort) (to (Hier) :after 0.03))) Dort)
(is (states (Hier) ((Hier) (to (Dort) :after 0.02)) ((Dort) (back-to (Hier) :when {}))) Dort)
```

## Was das Modell nicht enthält

Wo ein Ausdruck keinen Wert hat oder scheitert, hält das Modell noch an, wie bei den Abläufen ([[91-sequences]]). Ein Enum, dem ein Swap einen neuen Fall gibt, wartet auf eine Antwort auf E17 (Kasten `shapes` in [[69-swap]]).
