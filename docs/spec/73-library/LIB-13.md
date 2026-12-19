---
type: rule
id: LIB-13
title: "`>=`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-13 `>=`

> `(>= a b)` ist `(or (< b a) (= a b))`.

Satz N13 zu P3 ([[ADR-0088]]). Nach [[NUM-17]] sind 0.0 und -0.0 gleich:

```fuga clean value=true
(>= 0.0 -0.0)
```

```fuga clean value=false
(>= 1 2)
```

## Modell

```python
COMPARED['>='] = lambda a, b: is_less(b, a) or is_equal(a, b)
```
