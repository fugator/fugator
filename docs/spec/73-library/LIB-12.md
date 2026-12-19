---
type: rule
id: LIB-12
title: "`<=`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-12 `<=`

> `(<= a b)` ist `(or (< a b) (= a b))`.

Satz N12 zu P3 ([[ADR-0088]]).

```fuga clean value=true
(<= 1.0 1.0)
```

```fuga clean value=false
(<= 2 1)
```

## Modell

```python
COMPARED['<='] = lambda a, b: is_less(a, b) or is_equal(a, b)
```
