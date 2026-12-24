---
type: rule
id: LET-18
title: "Ein Name, den ein `let` mehrmals bindet"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`lookup_let` in [[LET-03]] nimmt die erste, die es findet"
---
# LET-18 Ein Name, den ein `let` mehrmals bindet

> Bindet ein `let` einen Namen mehr als einmal, meint jeder Gebrauch die erste dieser Bindungen.

Satz S6c zu P6 ([[ADR-0109]]). Das Programm ist schon falsch ([[LET-02]]); der Satz sagt, was dazu kommt. `x` meint in Zeile 1 die Bindung in Zeile 2, und die braucht `a`:

```fuga finding=E-KAUSAL-01@1,E-NAME-02@3
(let [a x
      x a
      x 2]
  a)
```

Sind die zwei Bindungen vertauscht, ist kein Kreis da, nur ein Vorwärtsverweis:

```fuga finding=E-NAME-01@1,E-NAME-02@3
(let [a x
      x 2
      x a]
  a)
```
