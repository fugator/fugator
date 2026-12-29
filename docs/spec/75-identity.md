---
type: chapter
title: "Identität und Zufall"
status: draft
date: 2026-12-20
needs:
  - "[[69-swap]]"
  - "[[74-time]]"
---
# Identität und Zufall

Das Kapitel bringt aus dem Paket „Kurve, Id und Zufall“ ([[ADR-0092]]) `kern.md` 4.6: den Typ `Id` und seine drei Quellen `event-id`, `new-id` und `id-of`, Zufall mit `random`, `random2` und `random3`, und `hash` und `hash-float`, die nur aus ihren Argumenten rechnen.

## Der Lauf

`new-id` und `event-id` hängen an der Sitzung, und die Sitzung ist der Lauf ([[ADR-0092]], P13), im Modell eine `Session` ([[65-stored]]). Einen Lauf erkennt das Modell an dem, was er behält (`starts` in [[61-ports]]): Ein Swap nimmt es mit, ein Neustart beginnt es neu ([[69-swap]], [[65-stored]]). Dort merkt er sich auch den ersten Tick jeder Island in ihm: Nach jedem Tick sagt ihm `compute`, welcher es war (`TOLD`). Eine Island, die nach einem Neustart wieder aufnimmt, bringt ihren ersten Tick mit, denn sie rechnet weiter, als hätte sie nicht angehalten ([[STORE-23]]); das sagt ihm `restart` (`RESUMED`). Rechnet `main` allein, wie die Treiber es tun, hat der Tick keine Nummer und keinen Lauf; dort hält das Modell an, wie an `now` (Kasten `time-values` in [[60-islands]]).

```python
import struct

FIRST = 'first tick'          # in what a run keeps (starts): the first tick of each island in it


def run_of(node, run, what):
    """What the run keeps (starts), and the number of this tick of the island since its start in the run (RAND-03)."""
    turn = run.island
    if turn.k is None:
        not_modelled('time-values', f'{what} in Zeile {node.line}: ein Tick ohne Nummer')
    kept = turn.islands.starts
    return kept, turn.k - kept.get((turn.name, FIRST), turn.k)


def first_tick(islands, name, k, effects):
    islands.starts.setdefault((name, FIRST), k)


TOLD.append(first_tick)


def resumed_first(before, after, names):
    """An island that resumes after a restart computes on as if it had not stopped (STORE-23): its ticks count from its
    first start, not from the restart (RAND-03)."""
    for name in names:
        if (name, FIRST) in before.starts:
            after.starts[(name, FIRST)] = before.starts[(name, FIRST)]


RESUMED.append(resumed_first)


def counted_on(s, new):
    """A swap begins no run: an island counts its ticks on, also at another rate; one that is gone does not come back,
    and a later one of its name begins at 0 (RAND-03, SWAP-03)."""
    starts = new.islands.starts = dict(s.islands.starts)       # the version before may still have a tick to compute (65-stored)
    for name, first in list(starts):
        if name in new.done:
            starts[(name, first)] += new.done[name] - s.done[name]
        else:
            del starts[(name, first)]


SWAPPED.append(counted_on)
```

Die Aufrufstelle und die Nummer eines Falls ([[RAND-05]]) brauchen das ganze Programm; jeder Tick legt es unter `PROGRAM` ab ([[53-purity]]).

## `Id`

`Id` kennt der Prüfer der Typen schon ([[54-types]]): Es hat `=` ([[IFACE-01]]) und ist ein Schlüssel ([[EACH-21]]). Ein `Id` zeigt nichts von dem, woraus es kommt, und schreibt sich `Id` (T2 in [[ADR-0092]]); Beispiele vergleichen Ids mit `=`.

```python
@dataclass(frozen=True)
class Id:
    """An Id: its source and what it comes from (ID-02 to ID-05); it shows none of that (T2)."""
    source: str           # 'event-id', 'new-id' or 'id-of'
    parts: tuple
    run: object = field(default=None, compare=False)      # the run it comes from, kept for as long as the Id is

    def __str__(self):
        return 'Id'


library_calls('event-id', 'new-id', 'id-of')
```

![[ID-01]]

![[ID-08]]

![[NR-13]]

![[ID-02]]

![[ID-03]]

![[ID-04]]

![[ID-05]]

![[ID-06]]

![[ID-09]]

![[ID-07]]

## `hash` und `hash-float`

```python
library_calls('hash', 'hash-float')
WORD = 32           # the bits of a word that hash mixes (P12)
MASK = 2**WORD - 1
```

![[RAND-05]]

![[RAND-06]]

`hash`, `hash-float`, `random`, `random2` und `random3` rechnen über einem Raster Texel für Texel ([[LIB-59]]), im GPU-Körper und auf oberster Ebene. Ob `id-of` und `new-id` einen Wert auf der GPU nehmen, sagt kein Text; dort hält das Modell an ([[NR-13]]):

```fuga clean value=2x1x1[56370892;56370892]
(let [q (generate (vox 2 1 1) (fn [p] 0.75))]
  (generate (vox 2 1 1) (fn [p] (hash (texel q (ivec3 p.px.x 0 0))))))
```

```fuga clean value=gpu[0.24448341131210327] size=2x1
(random (sample (generate (rel 1.0) (fn [p] p.uv.x)) (vec2 0.5 0.5)))
```

```fuga clean open=library
(id-of (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

```fuga clean open=library
(new-id (sample (generate (vox 2 1 1) (fn [p] 0.5)) (vec3 0.5 0.5 0.5)))
```

Der Parameter `p` im Delegate von `generate` hat keine Wörter:

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (hash-float p)))
```

## Zufall

```python
SITES = {'random': 'random', 'random2': 'random', 'random3': 'random', 'new-id': 'new-id'}     # what counts together at one call site (RAND-02)
library_calls('random', 'random2', 'random3')
```

![[RAND-01]]

![[RAND-02]]

![[RAND-10]]

![[RAND-11]]

![[RAND-09]]

![[RAND-03]]

![[RAND-04]]

![[RAND-07]]

![[RAND-08]]

## Der Hinweis zu `random` und `new-id`

Wird ein `fn`, dessen Namen ein `let` bindet, aufgerufen, gibt `check` den Hinweis `W-HINWEIS-03`, wenn der `fn` `random` oder `new-id` liest ([[FN-17]], [[FN-20]]), an jedem Aufruf ([[FN-21]]): Ein Aufruf steht nie am Ort des `fn`. Er liest es dort, wo er steht, wenn es in seinem Körper steht, auch in einem `fn` darin, oder wenn er dort einen reinen Operator aufruft, der es an seiner Aufrufstelle liest ([[FN-22]]). Ein Operator liest es an seiner Aufrufstelle, wenn es in seinem Körper steht ([[RAND-02]]). Wo der Hinweis zu `(entered?)` ([[FN-17]]) oder zu `tick-dt` und `tick-rate` ([[FN-19]]) an einem Aufruf schon steht, kommt kein zweiter. Ein Delegate, den ein Operator aufruft, gilt als dort aufgerufen, wo er steht ([[FN-23]]); er ist kein Aufruf des Namens. Hier liest `r` über den reinen Operator `w`; der Hinweis nennt den Weg:

```fuga finding=W-HINWEIS-03@3 value=0.46557873487472534
(defop w [] -> Float (random 1))
(let [r (fn [] (w))]
  (r))
```

Liest der `fn` auch `(entered?)`, steht an einem Aufruf in einem anderen Kontext schon der Hinweis aus [[FN-17]], und keiner kommt dazu; am Aufruf im selben Kontext steht der Hinweis zu `random`. Der Hinweis zu einem anderen `fn` am selben Aufruf zählt nicht:

```fuga finding=W-HINWEIS-03@2,W-HINWEIS-03@3
(let [f (fn [] (if (entered?) (random 1) 0.0))]
  (+ (f)
     (if true (f) 0.0)))
```

```fuga finding=W-HINWEIS-03@3,W-HINWEIS-03@3
(let [f (fn [] (random 1))
      g (fn [] (entered?))]
  (if (if true (g) false) (f) 0.0))
```

Stehen zwei Aufrufe in einer Zeile, bekommt jeder den seinen:

```fuga finding=W-HINWEIS-03@2,W-HINWEIS-03@2
(let [f (fn [] (if (entered?) (random 1) 0.0))]
  (+ (f) (if true (f) 0.0)))
```

```python
def site_where_it_stands(part, facts, pure, seen=()):
    """The way to a random or new-id that this fn or defop reads where it stands, as a text; None if it reads none.
    pure holds the calls of an operator without state (DEFOP-19)."""
    for node in calls_of(facts, lambda head: head in SITES):
        if lies_in(node.path, part.path):
            return f'{node.items[0].text} in Zeile {node.line}'
    for call, callee in calls_and_names(facts):
        if lies_in(call.path, part.path) and id(call) in pure and id(callee) not in seen:
            rest = site_where_it_stands(callee, facts, pure, seen + (id(callee),))
            if rest is not None:
                return f'{callee.items[1].text}, {rest}'
    return None


@rule('FN-20')
def hint_for_sites(facts):
    fns, names = facts.notes.get('fns', []), bare_operator_names(facts)
    pure = {id(call) for call, cell, read in derived(facts) if cell is None} if fns or names else set()
    elsewhere = (lambda part: bit_it_reads(part, facts), contexts_between), (lambda part: time_where_it_stands(part, facts, pure), bodies_between)
    there = {call for way in elsewhere for hints in (hints_at_calls, hints_at_names) for call, *_ in hints(facts, *way)}    # where a hint stands already (FN-17, FN-19)
    for at, part in [(fn, fn) for fn, owner in fns] + names:                      # the bare name of a defop stands for a fn (FN-16)
        what = site_where_it_stands(part, facts, pure)
        for call in calls_through(at.path, facts) if what is not None else ():
            if call.path not in there:
                yield hint(call, at, what, 'der fn' if at is part else f'der Name {at.name}')
```
