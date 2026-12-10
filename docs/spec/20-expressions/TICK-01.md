---
type: rule
id: TICK-01
title: "Oberste Ebene"
status: decided
source: "kern 7 Nr. 3 (E13)"
decisions:
  - "[[ADR-0023]]"
---
# TICK-01 Oberste Ebene

> Ausdrücke auf oberster Ebene des Wurzelmoduls bilden die Island `main` im Bildtakt.

Die oberste Ebene läuft in jedem Tick:

```fuga clean value=1,2,3
(let [n (+ (prev n 0) 1)]
  n)
```

Mehrere Ausdrücke auf oberster Ebene sind ein Körper ([[LET-05]]): Alle vor dem letzten sind Wirkungen, und die kennt das Modell noch nicht.

```fuga open=effects
(+ 0 1)
(+ 1 1)
```

Eine Definition auf oberster Ebene gehört nicht zu diesen Ausdrücken ([[ADR-0023]]). Der Code unten zählt sie noch mit; bis zu `tick` kommt aber noch keine, denn an jedem `defop` hält der Prüfer an ([[52-defop]]), und jede andere Definition ist für ihn ein Operator, den er nicht kennt.

## Modell

Weil das Modell keine Typen kennt, prüft es am Ende jedes Ticks, ob eine Zelle die Art ihrer Zahl wechselt: was sie davor hielt, was ein `prev` in diesem Tick aus ihr gelesen hat und was sie jetzt hält, auch wenn der Zustand dort neu begann ([[NUM-05]]). Ebenso prüft es den Wert des Programms über alle Ticks.

```python
def tick(trees, cells):
    if len(trees) > 1:
        not_modelled('effects', f'{len(trees)} Ausdrücke auf oberster Ebene')
    run = Run(cells, {})
    value = None
    for tree in trees:
        value = evaluate(tree, Env({}, {}), run)
    kept = {cell: v for cell, v in cells.items() if not any(lies_in(cell[0], part) for part in run.anew)}
    after = {**kept, **run.fresh}                        # a cell is (place, name)
    for cell, now in after.items():
        before = [cells[cell]] if cell in cells else []
        one_kind(before + [v for c, v in run.reads if c == cell] + [now], 'eine Zelle')
    return value, after


def run_program(trees, ticks):
    cells, values = {}, []
    for _ in range(ticks):
        value, cells = tick(trees, cells)
        values.append(value)
    one_kind(values, 'der Wert des Programms')
    return values
```
