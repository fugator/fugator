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

Weil das Modell keine Typen kennt, prüft es am Ende jedes Ticks, ob eine Zelle die Art ihres Werts wechselt: was sie davor hielt, was ein `prev` in diesem Tick aus ihr gelesen hat und was sie jetzt hält, auch wenn der Zustand dort neu begann ([[NUM-05]]). Ebenso prüft es den Wert des Programms über alle Ticks. Was ein `prev` nicht aus einem früheren Tick lesen darf, ohne dass das Modell anhält, nennen die Haken in `CARRIED`: Events ([[PORT-05]]). Außer dem Wert und den Zellen gibt ein Tick seine Wirkungen zurück, in ihrer Folge ([[EFFECT-14]]); `run_ticks` sammelt beides je Tick von `main`. Nennt der Lauf die Bezugsgröße von `main`, kennt jeder Tick von `main` sie, für `(rel k)` ([[RASTER-18]]); ein Beispiel nennt sie mit `size=` ([[ADR-0062]]).

`main` rechnet neben den anderen Islands des Programms, und wann welche Island einen Tick rechnet, sagt [[61-ports]]; `tick` rechnet einen Tick einer von ihnen. Ihr Körper sind die Ausdrücke, die sie rechnet, und zu Beginn gibt sie ihm die Namen ihrer Eingänge ([[PORT-20]]). Rechnet `tick` ohne Island, ist es ein Tick von `main`, das allein läuft, wie die Treiber es rechnen: mit seinem Takt ([[ISLAND-23]]), ohne Eingang und ohne zugestellte Nachricht.

```python
ALONE = []                # what a tick of main reads when it runs alone, as the drivers run it: its clock, no message (61-ports)
SCHEDULE = []             # how the islands of a program run side by side: function(trees, island, ticks) -> what each tick of it gives (61-ports)
CARRIED = []              # what a prev may not read from an earlier tick: function(value) that stops the model there (61-ports: events)


def tick(trees, cells, island=None, size=None):
    island = island or ALONE[0]
    run, env = Run(cells, {}, island=island, size=size), Env({}, {})
    for define in DEFINED:
        define(trees, env)
    island.enter(env, run)                               # the names of its inputs (PORT-20)
    body = expressions(trees) if island.body is None else island.body
    value = evaluate_body(body, env, run)                # the expressions of main, or the body of an island, are a body (TICK-06)
    for cell, read in run.reads:
        if cells.get(cell) is read:
            for carried in CARRIED:
                carried(read)
    kept = {cell: v for cell, v in cells.items() if not any(lies_in(cell[0], part) for part in run.anew)}
    after = {**kept, **run.fresh}                        # a cell is (place, name)
    for cell, now in after.items():
        before = [cells[cell]] if cell in cells else []
        one_kind(before + [v for c, v in run.reads if c == cell] + [now], 'eine Zelle')
    return value, after, run.effects


def run_ticks(trees, ticks, size=None):
    """What each tick of main gives: its value and its effects (P1 in ADR-0041), next to the other islands (61-ports), at its reference size, if any."""
    seen = SCHEDULE[0](trees, 'main', ticks, size=size)
    one_kind([value for value, _ in seen], 'der Wert des Programms')
    return seen


def run_program(trees, ticks):
    return [value for value, _ in run_ticks(trees, ticks)]
```
