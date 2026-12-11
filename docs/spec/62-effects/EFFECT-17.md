---
type: rule
id: EFFECT-17
title: "Die Nummer einer Wirkung"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Kennungen von Wirkungen kennt das Modell nicht (Kasten `effect-ids` in [[62-effects]]); die Folge, deren Stelle die Nummer ist, gibt `run_ticks` zurück ([[TICK-01]])"
---
# EFFECT-17 Die Nummer einer Wirkung

> Die Nummer in der Kennung einer Wirkung nach außen ist ihre Stelle in der Folge der Wirkungen ihres Ticks.

Aus P6 ([[ADR-0041]]), als Satz N13. N19 Punkt 1 (`brainstorming/nd-abschluss.md`): "Eine Wirkung nach außen trägt eine Kennung aus Island, Tick und Nummer und wird nie zweimal ausgeführt." Die Folge ist die aus [[EFFECT-14]]. Damit ergibt ein Tick bei jeder Wiederholung dieselben Wirkungen mit denselben Kennungen ([[ZS-10]]). Ob die Stelle ab 0 oder ab 1 zählt, sagt der Satz nicht. Im Automaten von [[60-islands]] zählt die Nummer `n` die Nachrichten eines Ticks in dieser Folge ([[ISLAND-02]], [[ISLAND-08]]).

Nach dem Satz hat `(send 1 -> p)` die erste Stelle in der Folge des Ticks und `(send 2 -> q)` die zweite; `(nothing)` ist keine Wirkung ([[EFFECT-03]]). Das Modell hält an den Zielen an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(send 1 -> p)
(send 2 -> q)
(nothing)
```

```pycon
>>> [target for target, value, line in run_ticks(read('(send 1 -> p)\n(send 2 -> q)\n(nothing)'), 1)[0][1]]
['p', 'q']
```
