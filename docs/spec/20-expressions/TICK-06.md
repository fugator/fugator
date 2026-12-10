---
type: rule
id: TICK-06
title: "Die Ausdrücke von main sind ein Körper"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: `tick` in [[TICK-01]] hält an mehr als einem Ausdruck auf oberster Ebene an (Kasten `effects` in [[30-names]])"
---
# TICK-06 Die Ausdrücke von `main` sind ein Körper

> Mehrere Ausdrücke von `main` sind ein Körper; für sie gilt LET-05 wie für jeden Körper.

Bestätigt als Z1 ([[ADR-0041]]), aus [[TICK-01]] mit [[LET-05]]; der Text unter [[TICK-01]] sagt es schon. Der Wert von `main` ist der seines letzten Ausdrucks, und alle davor haben den Typ `Unit` ([[LET-12]]). Welche Ausdrücke auf oberster Ebene zu `main` gehören, sagt für Deklarationen [[TICK-05]] und für Definitionen [[ADR-0023]], die Antwort auf [[NR-23]].

Das Beispiel von [[TICK-01]]: `(+ 0 1)` ist ein `Int` vor dem letzten Ausdruck, nach [[LET-12]] ein Fehler in Zeile 1. Das Modell hält heute an den zwei Ausdrücken an:

```fuga clean open=effects
(+ 0 1)
(+ 1 1)
```

`(send 1 -> p)` hat den Typ `Unit` ([[LET-12]]) und darf deshalb vor dem letzten Ausdruck stehen. Nach dem Satz sendet `main` in jedem Tick 1 an `p`, und sein Wert ist 2; das Modell hält heute an `send` an:

```fuga clean open=library
(send 1 -> p)
2
```
