---
type: rule
id: LIB-15
title: "`max`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-15 `max`

> `(max a b)` ist `b`, wenn `(< a b)` gilt oder `a` NaN ist, und sonst `a`.

Satz N15 zu P4 ([[ADR-0088]]). Bei Gleichstand das erste:

```fuga clean value=0.0
(max 0.0 -0.0)
```

```fuga clean value=-0.0
(max -0.0 0.0)
```

```fuga clean value=2
(max 1 2)
```

```fuga clean value=[1.0|1.0]
(let [x (/ 0.0 0.0)] [(max x 1.0) (max 1.0 x)])
```

## Modell

```python
SCALAR['max'] = lambda a, b: b if is_less(a, b) or a != a else a
```
