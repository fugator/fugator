---
type: chapter
title: "Identität und Zufall"
status: draft
date: 2026-12-20
needs:
  - "[[57-bypass]]"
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
```

Wie [[TICK-01]] einen Tick rechnet, sieht das Programm nur über seine Definitionen; die Aufrufstelle und die Nummer eines Falls ([[RAND-05]]) brauchen das ganze Programm. Jeder Tick legt es deshalb unter einen Namen, den kein Wort tragen kann ([[READ-01]]).

```python
PROGRAM = '{program}'         # no word carries a curly bracket (READ-01)


def keep_program(trees, env):
    env.values[PROGRAM] = trees


DEFINED.append(keep_program)
```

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

![[NR-13]]

![[ID-02]]

![[ID-03]]

![[ID-04]]

![[ID-05]]

![[ID-06]]

![[ID-07]]

## `hash` und `hash-float`

```python
library_calls('hash', 'hash-float')
WORD = 32           # the bits of a word that hash mixes (P12)
MASK = 2**WORD - 1
```

![[RAND-05]]

![[RAND-06]]

Ein Raster an `hash`, `random`, `id-of` oder `new-id` sieht der Prüfer und hält an (`library_types` in [[73-library]]). Einen Wert auf der GPU, etwa den von `texel` oder `sample`, sieht er nicht ([[66-gpu]]). Kommt einer beim Rechnen an, rechnet das Modell ihn nicht als seinen Texel, auch nicht in einem GPU-Körper, in dem `hash` und `random` gehen ([[ADR-0092]]), und hält an (Kasten `raster-signatures` in [[67-rasters]]):

```python
def mixed_values(head, node, env, run):
    """The values that hash, hash-float, random, id-of and new-id take (library_values); over a raster the checker did not see,
    the model stops (66-gpu)."""
    values = library_values(head, node, env, run)
    if any(isinstance(v, Raster) for v in values):
        not_modelled('raster-signatures', f'{head} über einem Raster in Zeile {node.line}')
    return values
```

```fuga clean open=raster-signatures
(let [q (generate (vox 2 1 1) (fn [p] 0.75))]
  (generate (vox 2 1 1) (fn [p] (hash (texel q (ivec3 p.px.x 0 0))))))
```

```fuga clean open=raster-signatures size=2x1
(random (sample (generate (rel 1.0) (fn [p] p.uv.x)) (vec2 0.5 0.5)))
```

```fuga clean open=raster-signatures
(id-of (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

```fuga clean open=raster-signatures
(new-id (sample (generate (vox 2 1 1) (fn [p] 0.5)) (vec3 0.5 0.5 0.5)))
```

Den Typ von `p` im Delegate von `generate` kennt der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]); `p` hat keine Wörter, und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (hash-float p)))
```

## Zufall

```python
SITES = {'random': 'random', 'random2': 'random', 'random3': 'random', 'new-id': 'new-id'}     # what counts together at one call site (RAND-02)
library_calls('random', 'random2', 'random3')
```

![[RAND-01]]

![[RAND-02]]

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

```python
def site_where_it_stands(part, facts, pure, seen=()):
    """The way to a random or new-id that this fn or defop reads where it stands, as a text; None if it reads none.
    pure holds the calls of an operator without state (DEFOP-19)."""
    for node in calls_of(facts, lambda head: head in SITES):
        if lies_in(node.path, part.path):
            return f'{node.items[0].text} in Zeile {node.line}'
    for call, callee in operator_calls(facts):
        if lies_in(call.path, part.path) and id(call) in pure and id(callee) not in seen:
            rest = site_where_it_stands(callee, facts, pure, seen + (id(callee),))
            if rest is not None:
                return f'{callee.items[1].text}, {rest}'
    return None


@rule('FN-20')
def hint_for_sites(facts):
    fns = facts.notes.get('fns', [])
    pure = {id(call) for call, cell, read in derived(facts) if cell is None} if fns else set()
    other = [f for code in ('FN-17', 'FN-19') for f in RULES[code](facts)]     # where a hint stands already
    for fn, owner in fns:
        what = site_where_it_stands(fn, facts, pure)
        if owner is None or what is None:
            continue
        for call, head in facts.notes.get('calls', []):
            if head.binding is owner and not any(f.line == call.line and f.text.startswith(f'der fn aus Zeile {fn.line} ') for f in other):
                yield hint(call, fn, what)
```
