---
type: rule
id: EACH-16
title: "Zustand im Element-Körper lebt, solange der Schlüssel vorkommt"
status: decided
source: "kern 4.5 Nr. 2 (E3)"
decisions:
  - "[[ADR-0052]]"
---
# EACH-16 Zustand im Element-Körper lebt, solange der Schlüssel vorkommt

> Zustand im Element-Körper lebt, solange der Schlüssel bei einer Aktivierung des `for-each` vorkommt; danach gilt wieder der Startwert.

Der erste Satz von kern 4.5 Nr. 2, wörtlich ([[ADR-0052]], Z15). Hier fehlt der Schlüssel 6 in Tick 2; sein Zähler endet dort und beginnt in Tick 3 mit dem Startwert:

```fuga clean value=[1|1],[2],[3|1],[4|2]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (= t 1) [5] [5 6]) :key x]
    (let [n (+ (prev n 0) 1)] n)))
```

Wann genau der Zustand endet, sagen [[EACH-17]] und [[EACH-18]].

## Modell

Nach einem Lauf des `for-each` endet jedes Element, das Zellen hat, aber in diesem Lauf fehlte: Seine Zellen beginnen neu, wie in einem `reset-when` ([[RESET-02]]).

```python
def ended(node, present, run):
    """Elements a run of the for-each does not have: their state ends."""
    depth = len(node.path) + 1
    for place, name in run.cells:
        here = place[:depth]
        if (len(place) >= depth and here[:-1] == node.path and isinstance(here[-1], tuple)
                and here[-1][0] == EACH and here not in present and here not in run.anew):
            run.anew.append(here)
```
