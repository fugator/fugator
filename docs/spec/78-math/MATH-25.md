---
type: rule
id: MATH-25
title: "`limit-length` mit einer Grenze unter 0"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-25 `limit-length` mit einer Grenze unter 0

> Ist `m` kleiner als 0, rechnet `limit-length` mit 0.

Satz N20 zu P7 ([[ADR-0107]]); sonst kehrte der Vektor seine Richtung um. Jede Komponente wird mit 0 multipliziert, und eine negative behält ihr Vorzeichen, als −0.0, das gleich 0.0 ist ([[NUM-17]]):

```fuga clean value=[0.0|0.0]
(let [v (limit-length (vec2 3.0 4.0) -1.0)] [v.x v.y])
```

```fuga clean value=[-0.0|0.0]
(let [v (limit-length (vec2 -3.0 4.0) -1.0)] [v.x v.y])
```

```fuga clean value=true
(= (limit-length (vec2 -3.0 4.0) -1.0) (vec2 0.0 0.0))
```

## Modell

```python
def not_below_zero(m):
    return 0.0 if m < 0.0 else m
```
