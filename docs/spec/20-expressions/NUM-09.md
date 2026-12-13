---
type: rule
id: NUM-09
title: "Literal mit Punkt"
status: proposed
decisions:
  - "[[ADR-0017]]"
implementation: "number_of in 20-expressions"
---
# NUM-09 Literal mit Punkt

> Ein Zahlliteral mit Punkt ist ein `Float`.

Mit Punkt geschrieben ist ein Literal immer ein `Float`, auch wenn sein Wert eine ganze Zahl ist, und das Modell rechnet:

```fuga clean value=2.0
2.0
```

```fuga clean value=1.5
(+ 1.0 0.5)
```
