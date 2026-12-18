---
type: rule
id: LIB-26
title: "NaN wird 0"
status: decided
decisions:
  - "[[ADR-0088]]"
implementation: "nicht im Modell: es rechnet kein NaN (Kasten non-finite in 20-expressions)"
---
# LIB-26 NaN wird 0

> Wird ein NaN zum `Int` oder zur `Duration`, ist das Ergebnis 0.

Satz N26 zu P9 ([[ADR-0088]]). Das Modell rechnet kein NaN (Kasten `non-finite` in [[20-expressions]]); dort hält es an:

```fuga clean open=non-finite
(int (sqrt -1.0))
```
