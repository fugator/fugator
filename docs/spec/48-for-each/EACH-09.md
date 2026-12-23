---
type: rule
id: EACH-09
title: "Der Index beginnt bei 0"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus `bound` in [[EACH-13]]: Der Index ist die Position, die `members` in [[EACH-05]] zählt, von 0 an"
---
# EACH-09 Der Index beginnt bei 0

> Der Index eines `for-each` beginnt bei 0.

Satz N12 zu P2 ([[ADR-0052]]); P2 hat keine Karte zum Index eines `for-each`, nur zum Schritt-Delegate ([[COLL-39]]).

```fuga clean value=[0|1|2]
(for-each [x [5 6 7] :index i] i)
```

Über einen Pool ist der Index die Platznummer (kern 5.2 Nr. 4), ebenfalls ab 0. Hier sind die Plätze 0 und 1 belegt:

```fuga clean value=<0|1|_|_>
(for-each [p (append (pool Int :capacity 4 :domain :cpu) [7 8]) :index i] i)
```

Er ist ein `Int`:

```fuga finding=E-TYP-09@1
(for-each [x [5 6 7] :index i] (+ i 0.5))
```
