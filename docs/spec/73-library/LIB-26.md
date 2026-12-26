---
type: rule
id: LIB-26
title: "NaN wird 0"
status: decided
decisions:
  - "[[ADR-0088]]"
implementation: "`int_of` in [[RASTER-94]]"
---
# LIB-26 NaN wird 0

> Wird ein NaN zum `Int` oder zur `Duration`, ist das Ergebnis 0.

Satz N26 zu P9 ([[ADR-0088]]).

```fuga clean value=0
(int (sqrt -1.0))
```

```fuga clean value=[0|0|0]
(let [x (/ 0.0 0.0)] [(floor-int x) (ceil-int x) (round-int x)])
```
