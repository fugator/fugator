---
type: rule
id: TICK-06
title: "Die Ausdrücke von main sind ein Körper"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "kein eigener Code: `tick` ([[TICK-01]]) rechnet die Ausdrücke von `main` als Körper (`evaluate_body`), und [[LET-12]] prüft sie wie jeden Körper"
---
# TICK-06 Die Ausdrücke von `main` sind ein Körper

> Mehrere Ausdrücke von `main` sind ein Körper; für sie gilt LET-05 wie für jeden Körper.

Bestätigt als Z1 ([[ADR-0041]]), aus [[TICK-01]] mit [[LET-05]]; der Text unter [[TICK-01]] sagt es schon. Der Wert von `main` ist der seines letzten Ausdrucks, und alle davor haben den Typ `Unit` ([[LET-12]]). Welche Ausdrücke auf oberster Ebene zu `main` gehören, sagt für Deklarationen [[TICK-05]] und für Definitionen [[ADR-0023]], die Antwort auf [[NR-23]].

Das Beispiel von [[TICK-01]]: `(+ 0 1)` ist ein `Int` vor dem letzten Ausdruck, nach [[LET-12]] ein Fehler in Zeile 1:

```fuga finding=E-TYP-08@1
(+ 0 1)
(+ 1 1)
```

`(nothing)` hat den Typ `Unit` ([[EFFECT-03]]) und darf vor dem letzten Ausdruck stehen; der Wert von `main` ist 2:

```fuga clean value=2,2
(nothing)
2
```

`(send 1 -> p)` hat den Typ `Unit` ([[EFFECT-19]]) und darf deshalb vor dem letzten Ausdruck stehen. Nach dem Satz sendet `main` in jedem Tick 1 an `p`, und sein Wert ist 2. Ob `main` einen Port `p` hat, den niemand deklariert, ist offen, und dort hält das Modell an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(send 1 -> p)
2
```

```pycon
>>> run_ticks(read('(send 1 -> p)\n2'), 2)
[(2, [('p', 1, 1)]), (2, [('p', 1, 1)])]
```
