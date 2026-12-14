---
type: rule
id: TICK-01
title: "Oberste Ebene"
status: decided
source: "kern 7 Nr. 3 (E13)"
---
# TICK-01 Oberste Ebene

> Ausdrücke auf oberster Ebene des Wurzelmoduls bilden die Island `main` im Bildtakt.

Die oberste Ebene läuft in jedem Tick:

```fuga clean value=1,2,3
(let [n (+ (prev n 0) 1)]
  n)
```

Mehrere Ausdrücke auf oberster Ebene sind ein Körper ([[LET-05]], [[TICK-06]]): Alle vor dem letzten sind Wirkungen und haben den Typ `Unit`. `(+ 0 1)` ist ein `Int` vor dem letzten Ausdruck und deshalb ein Fehler ([[LET-12]]):

```fuga finding=E-TYP-08@1
(+ 0 1)
(+ 1 1)
```

Eine Definition auf oberster Ebene gehört nicht zu diesen Ausdrücken ([[TICK-03]]). Der Code unten rechnet deshalb nur die übrigen Formen; was die Definitionen definieren, gilt in ihnen ([[52-defop]]).

## Modell

Weil das Modell keine Typen kennt, prüft es am Ende jedes Ticks, ob eine Zelle die Art ihres Werts wechselt: was sie davor hielt, was ein `prev` in diesem Tick aus ihr gelesen hat und was sie jetzt hält, auch wenn der Zustand dort neu begann ([[NUM-05]]). Ebenso prüft es den Wert des Programms über alle Ticks. Außer dem Wert und den Zellen gibt ein Tick seine Wirkungen zurück, in ihrer Folge ([[EFFECT-14]]); `run_ticks` sammelt beides je Tick. Nennt der Lauf die Bezugsgröße von `main`, kennt jeder Tick sie, für `(rel k)` ([[RASTER-18]]); ein Beispiel nennt sie mit `size=` ([[ADR-0062]]).

```python
def tick(trees, cells, size=None):
    run, env = Run(cells, {}, size=size), Env({}, {})
    for define in DEFINED:
        define(trees, env)
    value = evaluate_body(expressions(trees), env, run)  # the expressions of main are a body (TICK-06)
    kept = {cell: v for cell, v in cells.items() if not any(lies_in(cell[0], part) for part in run.anew)}
    after = {**kept, **run.fresh}                        # a cell is (place, name)
    for cell, now in after.items():
        before = [cells[cell]] if cell in cells else []
        one_kind(before + [v for c, v in run.reads if c == cell] + [now], 'eine Zelle')
    return value, after, run.effects


def run_ticks(trees, ticks, size=None):
    """What each tick gives: the value of main and its effects (P1 in ADR-0041), at the reference size of main, if any."""
    cells, seen = {}, []
    for _ in range(ticks):
        value, cells, effects = tick(trees, cells, size)
        seen.append((value, effects))
    one_kind([value for value, _ in seen], 'der Wert des Programms')
    return seen


def run_program(trees, ticks):
    return [value for value, _ in run_ticks(trees, ticks)]
```
