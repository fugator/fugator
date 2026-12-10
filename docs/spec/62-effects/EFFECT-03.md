---
type: rule
id: EFFECT-03
title: "nothing"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt weder `(nothing)` noch den Typ `Unit` und hält an `nothing` an wie an jedem Operator, den es nicht kennt (Kasten `library` in [[20-expressions]])"
---
# EFFECT-03 `(nothing)`

> `(nothing)` ist ein Ausdruck vom Typ `Unit`, der nichts tut.

Bestätigt als Z2 ([[ADR-0041]]), aus K4 ([[ADR-0003]]): "`if` hat zwei Zweige gleichen Typs. `(when c k)` ist `(if c k (nothing))`, hat den Typ `Unit` und steht nur, wo Wirkungen stehen dürfen." Damit das `if` den Typ `Unit` hat, muss `(nothing)` ihn haben.

Mit `an` falsch läuft der Zweig mit `(nothing)`, und das Programm sendet nichts. Das Modell hält heute an `send` und `nothing` an:

```fuga clean open=library
(let [an false]
  (if an (send 1 -> p) (nothing)))
```

Weil `(nothing)` den Typ `Unit` hat, darf es vor dem letzten Ausdruck eines Körpers stehen ([[LET-12]]); der Wert ist 1:

```fuga clean open=library
(let []
  (nothing)
  1)
```
