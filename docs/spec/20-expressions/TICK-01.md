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

Mehrere Ausdrücke auf oberster Ebene sind ein Körper ([[LET-05]]): Alle vor dem letzten sind Wirkungen, und die kennt das Modell noch nicht.

```fuga open=effects
(+ 0 1)
(+ 1 1)
```

Eine Definition auf oberster Ebene gehört nicht zu diesen Ausdrücken ([[TICK-03]]). Der Code unten rechnet deshalb nur die übrigen Formen; was die Definitionen definieren, gilt in ihnen ([[52-defop]]).

## Modell

Weil das Modell keine Typen kennt, prüft es am Ende jedes Ticks, ob eine Zelle die Art ihrer Zahl wechselt: was sie davor hielt, was ein `prev` in diesem Tick aus ihr gelesen hat und was sie jetzt hält, auch wenn der Zustand dort neu begann ([[NUM-05]]). Ebenso prüft es den Wert des Programms über alle Ticks.

`main` rechnet neben den anderen Islands des Programms, und wann welche Island einen Tick rechnet, sagt [[61-ports]]; `tick` rechnet einen Tick einer von ihnen. Ihr Körper sind die Ausdrücke, die sie rechnet, und zu Beginn gibt sie ihm die Namen ihrer Eingänge ([[PORT-20]]). Rechnet `tick` ohne Island, ist es ein Tick von `main`, das allein läuft, wie die Treiber es rechnen: mit seinem Takt ([[ISLAND-23]]), ohne Eingang und ohne zugestellte Nachricht.

```python
ALONE = []                # what a tick of main reads when it runs alone, as the drivers run it: its clock, no message (61-ports)
SCHEDULE = []             # how the islands of a program run side by side: function(trees, island, ticks) -> its values (61-ports)


def tick(trees, cells, island=None):
    island = island or ALONE[0]
    main = expressions(trees) if island.body is None else island.body
    if len(main) > 1:
        not_modelled('effects', f'{len(main)} Ausdrücke auf oberster Ebene')
    run, env = Run(cells, {}, island=island), Env({}, {})
    for define in DEFINED:
        define(trees, env)
    island.enter(env, run)                               # the names of its inputs (PORT-20)
    value = None
    for tree in main:
        value = evaluate(tree, env, run)
    kept = {cell: v for cell, v in cells.items() if not any(lies_in(cell[0], part) for part in run.anew)}
    after = {**kept, **run.fresh}                        # a cell is (place, name)
    for cell, now in after.items():
        before = [cells[cell]] if cell in cells else []
        one_kind(before + [v for c, v in run.reads if c == cell] + [now], 'eine Zelle')
    return value, after


def run_program(trees, ticks):
    values = SCHEDULE[0](trees, 'main', ticks)
    one_kind(values, 'der Wert des Programms')
    return values
```
