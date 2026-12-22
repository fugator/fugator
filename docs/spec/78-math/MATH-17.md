---
type: rule
id: MATH-17
title: "`pow` mit dem Exponenten 0"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-17 `pow` mit dem Exponenten 0

> `(pow x y)` ist 1.0, wenn `y` gleich 0.0 ist.

Satz N49 zu P19 ([[ADR-0107]]), auch bei der Basis 0, wo 0⁰ keinen Wert hat, wie IEEE 754 es für diese Stelle nennt. −0.0 ist gleich 0.0 ([[NUM-17]]).

```fuga clean value=1.0
(pow 0.0 0.0)
```

```fuga clean value=1.0
(pow 2.5 0.0)
```

```fuga clean value=1.0
(pow -8.0 -0.0)
```

## Modell

```python
def to_the_zero(x, y):
    return 1.0 if y == 0.0 else None
```
