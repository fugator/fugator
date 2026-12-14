---
type: rule
id: TYPE-16
title: "Eine Typvariable steht für jeden Typ"
status: decided
source: "kern 3 Nr. 5"
decisions:
  - "[[ADR-0063]]"
implementation: "`instantiate` in [[54-types]]: Jeder Aufruf gibt jeder Typvariablen einen frischen Typ, den die Argumente festlegen"
---
# TYPE-16 Eine Typvariable steht für jeden Typ

> Eine Typvariable steht für jeden Typ, auch für eine Liste (W4).

Z1.7 ([[ADR-0063]]). Hier steht `t` für eine Liste aus `Int`; der Wert ist 2:

```fuga clean value=2
(defop erstes [(x t)] -> t x)
(count (erstes (list 1 2)))
```

Und für einen `Float`; der Wert ist 1.5:

```fuga clean value=1.5
(defop erstes [(x t)] -> t x)
(erstes 1.5)
```

Über Sammlungen wird dabei nicht geliftet ([[COLL-04]]).
