---
type: rule
id: TICK-01
title: "Oberste Ebene"
status: proposed
source: "kern 7 Nr. 3 (E13)"
---
# TICK-01 Oberste Ebene

> Ausdrücke auf oberster Ebene des Wurzelmoduls bilden die Island `main` im Bildtakt.

```fuga clean value=2,2
(+ 0 1)
(+ 1 1)
```

## Modell

```python
def tick(trees, cells):
    run = Run(cells, {})
    value = None
    for tree in trees:
        value = evaluate(tree, Env({}, {}), run)
    kept = {cell: v for cell, v in cells.items() if not any(lies_in(cell[0], part) for part in run.anew)}
    return value, {**kept, **run.fresh}                  # a cell is (place, name)


def run_program(trees, ticks):
    cells, values = {}, []
    for _ in range(ticks):
        value, cells = tick(trees, cells)
        values.append(value)
    return values
```
