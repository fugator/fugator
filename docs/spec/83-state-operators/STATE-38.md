---
type: rule
id: STATE-38
title: "`ease-in-out`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-38 `ease-in-out`

> `(ease-in-out x)` ist unter 0.5 `(* 2.0 (* x x))` und sonst `(- 1.0 (* 2.0 (* (- 1.0 x) (- 1.0 x))))`.

Satz N46 zu P14 ([[ADR-0113]]): beides.

```fuga clean value=0.125
(ease-in-out 0.25)
```

```fuga clean value=[0.0|0.5|0.875|1.0]
[(ease-in-out 0.0) (ease-in-out 0.5) (ease-in-out 0.75) (ease-in-out 1.0)]
```

```fuga clean value=true
(= (ease-in-out 0.1) (* 2.0 (* 0.1 0.1)))
```

Ab 0.5 rechnet die zweite Hälfte; auf dem Bit ist das nicht dasselbe wie die erste:

```fuga clean value=true
(= (ease-in-out 0.9) (- 1.0 (* 2.0 (* (- 1.0 0.9) (- 1.0 0.9)))))
```

## Modell

```python
eased('ease-in-out', lambda x: times(2.0, times(x, x)) if x < 0.5 else minus(1.0, times(2.0, times(minus(1.0, x), minus(1.0, x)))))
```
