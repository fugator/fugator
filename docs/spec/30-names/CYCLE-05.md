---
type: rule
id: CYCLE-05
title: "Ein Verweis zwischen zwei Kreisen"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "in [[LET-03]]"
---
# CYCLE-05 Ein Verweis zwischen zwei Kreisen

> Ein Vorwärtsverweis liegt nur dann auf einem Kreis, wenn die Bindung, in der er steht, und die, auf die er zeigt, zum selben Kreis gehören.

Satz S6e zu P6 ([[ADR-0109]]). Er sagt, wann [[CYCLE-02]] gilt. Der Verweis von `a` auf `c` liegt auf keinem Kreis, denn `c` braucht `a` nicht; er bleibt, wenn beide Kreise repariert sind:

```fuga finding=E-KAUSAL-01@1,E-KAUSAL-01@2,E-NAME-01@1
(let [a (+ a c)
      c (+ c 1)]
  a)
```

Braucht `c` auch `a`, ist es ein Kreis, und der Vorwärtsverweis kommt nicht dazu:

```fuga finding=E-KAUSAL-01@1
(let [a (+ a c)
      c (+ c a)]
  a)
```
