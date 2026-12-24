---
type: rule
id: STATE-37
title: "`ease-out`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-37 `ease-out`

> `(ease-out x)` ist `(* x (- 2.0 x))`.

Satz N45 zu P14 ([[ADR-0113]]): langsam an.

```fuga clean value=0.4375
(ease-out 0.25)
```

```fuga clean value=[0.0|0.75|1.0]
[(ease-out 0.0) (ease-out 0.5) (ease-out 1.0)]
```

```fuga clean value=true
(= (ease-out 0.1) (* 0.1 (- 2.0 0.1)))
```

## Modell

```python
eased('ease-out', lambda x: times(x, minus(2.0, x)))
```
