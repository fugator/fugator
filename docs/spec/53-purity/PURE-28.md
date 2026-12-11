---
type: rule
id: PURE-28
title: "Ein fn ruft sich nie selbst auf"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "kein eigener Code: Der Name eines `fn` in seinem eigenen Körper ist ein Kreis ohne `prev` ([[CYCLE-01]], [[LET-06]])"
---
# PURE-28 Ein `fn` ruft sich nie selbst auf

> Ein `fn` ruft sich nie selbst auf: Das ist ein Kreis ohne `prev`, E-KAUSAL-01.

Der vierte Satz von Z12 ([[ADR-0042]]). Der Name, an den ein `let` den `fn` bindet, ist im Körper des `fn` sichtbar ([[LET-06]]), und ein Kreis im Graph muss durch ein `prev` laufen ([[CYCLE-01]]). Rekursion gibt es deshalb nur für einen Operator ([[PURE-25]]).

Das Modell meldet es schon:

```fuga finding=E-KAUSAL-01@1
(let [f (fn [n] (if (< n 1) 0 (f (- n 1))))]
  (f 3))
```

```fuga finding=E-KAUSAL-01@1
(let [f (fn [n] (f n))]
  (f 1))
```
