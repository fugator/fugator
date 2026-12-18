---
type: rule
id: LIB-53
title: "`drop-last` einer leeren Liste"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-53 `drop-last` einer leeren Liste

> `(drop-last xs)` einer leeren Liste `xs` ist die leere Liste.

Satz N53 zu P15 ([[ADR-0088]]).

```fuga clean value=[]
(drop-last (list Int))
```

## Modell

```python
# (drop-last xs) of an empty list: Python's xs[:-1] of an empty list is the empty list (eval_drop_last, LIB-52)
```
