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

Jeder Tick bekommt die Typen mit, die der Prüfer gefunden hat (`types_of`, [[54-types]]); an ihnen sieht er, welches Zahlliteral ohne Punkt ein `Float` ist ([[NUM-08]]). Was ein Tick nicht aus einem früheren lesen darf, ohne dass das Modell anhält, prüfen zu seinem Beginn die Haken in `CARRIED`: Events in einer Zelle, die ein `prev` liest ([[PORT-05]]). Außer dem Wert und den Zellen gibt ein Tick seine Wirkungen zurück, in ihrer Folge ([[EFFECT-14]]); `run_ticks` sammelt beides je Tick von `main`. Nennt der Lauf die Bezugsgröße von `main`, kennt jeder Tick von `main` sie, für `(rel k)` ([[RASTER-18]]); ein Beispiel nennt sie mit `size=` ([[ADR-0062]]).

`main` rechnet neben den anderen Islands des Programms, und wann welche Island einen Tick rechnet, sagt [[61-ports]]; `tick` rechnet einen Tick einer von ihnen. Ihr Körper sind die Ausdrücke, die sie rechnet, und zu Beginn gibt sie ihm die Namen ihrer Eingänge ([[PORT-20]]). Rechnet `tick` ohne Island, ist es ein Tick von `main`, das allein läuft, wie die Treiber es rechnen: mit seinem Takt ([[ISLAND-23]]), ohne Eingang und ohne zugestellte Nachricht.

```python
ALONE = []                # what a tick of main reads when it runs alone, as the drivers run it: its clock, no message (61-ports)
SCHEDULE = []             # how the islands of a program run side by side: function(trees, island, ticks) -> what each tick of it gives (61-ports)
EMPTIED = object()        # what a tick writes into a cell that holds nothing from then on
CARRIED = []              # what a tick may not read from an earlier one: function(run) that stops the model there (61-ports: events)

KEEPING = []              # what a tick may not leave in a cell: function(run) that stops the model there (64-collections: a pool of the other side)


def tick(trees, cells, island=None, size=None):
    island = island or ALONE[0]
    run, env = Run(cells, {}, types=types_of(trees), island=island, size=size), Env({}, {})
    for carried in CARRIED:
        carried(run)
    for define in DEFINED:
        define(trees, env)
    island.enter(env, run)                               # the names of its inputs (PORT-20)
    body = expressions(trees) if island.body is None else island.body
    value = tried(evaluate_body, body, env, run)         # the expressions of main, or the body of an island, are a body (TICK-06)
    island.leave(run)                                    # which cells it computed (SWAP-67)
    for keeping in KEEPING:
        keeping(run)
    kept = {cell: v for cell, v in cells.items() if not any(lies_in(cell[0], part) for part in run.anew)}
    after = {cell: v for cell, v in {**kept, **run.fresh}.items() if v is not EMPTIED}      # a cell is (place, name)
    return value, after, run.effects


def run_ticks(trees, ticks, size=None):
    """What each tick of main gives: its value and its effects (P1 in ADR-0041), next to the other islands (61-ports), at its reference size, if any."""
    return SCHEDULE[0](trees, 'main', ticks, size=size)


def run_program(trees, ticks):
    return [value for value, _ in run_ticks(trees, ticks)]
```
