---
type: rule
id: EVERY-02
title: "Wann der Körper läuft"
status: decided
source: "kern 7 Nr. 9 (E14)"
---
# EVERY-02 Wann der Körper läuft

> Der Körper läuft bei der ersten Aktivierung und in jedem Tick, in dem `c` wahr ist; dazwischen hält der Wert.

Der Wert der Form ist der Wert des Körpers bei seinem letzten Lauf. Einen Startwert braucht sie nicht, weil der Körper beim ersten Mal immer läuft (E14).

Beim ersten Mal läuft der Körper, auch wenn `c` falsch ist. Danach hält die Form diesen Wert:

```fuga clean value=1,1,1
(let [t (+ (prev t 0) 1)]
  (every-when false t))
```

```fuga clean value=1,2,3
(let [t (+ (prev t 0) 1)]
  (every-when true t))
```

`c` wechselt in jedem Tick; der Körper läuft im ersten Tick und in jedem Tick mit `c` wahr, und dazwischen steht der Wert:

```fuga clean value=1,2,2,4,4
(let [t (+ (prev t 0) 1)
      an (not (prev an true))]
  (every-when an t))
```

```fuga clean value=1,1,3,3,5
(let [t (+ (prev t 0) 1)
      an (not (prev an false))]
  (every-when an t))
```

Kurze Pulse zwischen zwei Läufen sind innen nicht sichtbar (E14). Im Beispiel läuft der Körper in den Ticks 1, 2 und 4, und `puls` ist nur im dritten Tick wahr:

```fuga clean value=false,false,false,false,false
(let [t (+ (prev t 0) 1)
      an (not (prev an true))
      puls (= t 3)]
  (every-when an puls))
```

Fällt der Puls auf einen Lauf, sieht ihn der Körper:

```fuga clean value=false,false,false,true,true
(let [t (+ (prev t 0) 1)
      an (not (prev an true))
      puls (= t 4)]
  (every-when an puls))
```

Die Form braucht ihre Bedingung bei jeder Aktivierung, auch bei der ersten, und den Körper nur, wenn er läuft ([[IF-02]]). Im ersten Beispiel ist die Bedingung nicht bestimmt; im zweiten wäre es der Körper ab dem zweiten Tick, aber dann läuft er nicht mehr:

```fuga clean open=library
(every-when tempo 1)
```

```fuga clean open=library
(let [t (+ (prev t 0) 1)]
  (every-when false (if (< t 2) t tempo)))
```

```fuga finding=E-TYP-09@1
(every-when 1 2)
```

Gibt der Körper in einem Tick eine Zahl, die nicht endlich ist, zeigt die Form sie in diesem Tick, und danach hält sie den letzten endlichen Wert ([[FINITE-05]]):

```fuga clean value=5.0,NaN,5.0,5.0
(let [t (+ (prev t 0) 1)]
  (every-when (= t 2) (if (= t 2) (/ 0.0 0.0) 5.0)))
```

## Modell

Die Bedingung rechnet `eval_every_when`, alles Übrige `run_slower`, das auch `(every n k)` rechnet ([[44-every-when]]). Der gehaltene Wert liegt in einer Zelle am Ort der Form; E16 Regel 1 zählt ihn zu den Zellen. Ist die Zelle leer, ist es die erste Aktivierung ([[EVERY-05]]). Löst ein `reset-when` um die Form in diesem Tick aus, fehlt die Zelle ([[RESET-02]]), und der Körper läuft ([[EVERY-06]]). Bevor er läuft, erfahren es die Funktionen in `RUNNING` ([[44-every-when]]). Die Zeit seit dem letzten Lauf hält eine zweite Zelle am selben Ort ([[EVERY-07]]).

```python
@form('every-when')
def eval_every_when(node, env, run):
    condition, body = every_when_parts(node)
    c = tried(evaluate, condition, env, run)
    if isinstance(c, NoValue):
        waited(node, run)                                # the body does not run, and the time since its last run goes on (EVERY-07)
        raise Missing(c)
    return run_slower(node, c, env, run)


def run_slower(node, c, env, run):
    """The body runs where the condition c is true or the activation is the first; otherwise the cell gives its value."""
    condition, body = every_when_parts(node)
    cell = (node.path, None)
    due = c or nothing_held(run.cells.get(cell))
    runs = due or any(f(node, run) for f in FORCED)      # once after a swap (EVERY-16)
    waited(node, run, runs, due)                         # what tick-dt is in the body (EVERY-07)
    if not runs:
        return from_cell(run.cells[cell])
    for note in RUNNING:
        note(node, run)
    return kept_in(cell, evaluate_body(body, env, run), run)
```

Hat der Körper mehrere Ausdrücke ([[LET-05]]), laufen alle nur, wenn er läuft: Im zweiten Tick sendet er nichts und hält den Wert 1. Die Sitzung rechnet ohne den Prüfer:

```pycon
>>> run_ticks(read('(let [n (+ (prev n 0) 1)]\n  (every-when (< 2 n)\n    (send n -> p)\n    n))'), 4)
[(1, [('p', 1, 3)]), (1, []), (3, [('p', 3, 3)]), (4, [('p', 4, 3)])]
```
