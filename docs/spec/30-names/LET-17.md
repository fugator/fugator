---
type: rule
id: LET-17
title: "Welche Bindung ein Name meint, den noch keine zeigt"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`lookup_let` in [[LET-03]]"
---
# LET-17 Welche Bindung ein Name meint, den noch keine zeigt

> Außerhalb von `prev` und `readback` meint ein Name, von dem an seiner Stelle noch keine Bindung sichtbar ist, die im innersten `let`, das ihn bindet.

Satz S6b zu P6 ([[ADR-0109]]). `x` kommt innen und außen erst später; es meint das innere, und das ist ein Kreis ([[CYCLE-01]]):

```fuga finding=E-KAUSAL-01@1
(let [y (let [x (+ x 1)] x)
      x 5]
  y)
```

Steht das äußere vorher, ist es sichtbar und gemeint ([[LET-06]]):

```fuga clean value=6
(let [x 5
      y (let [x (+ x 1)] x)]
  y)
```

Kommt der Name nur außen später, ist es ein Vorwärtsverweis dorthin ([[LET-03]]):

```fuga finding=E-NAME-01@1
(let [y (let [z (+ x 1)] z)
      x 5]
  y)
```

In einem `prev` ist so ein Name mehrdeutig ([[LET-04]]).
