---
type: rule
id: LIB-38
title: "`distance`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-38 `distance`

> `(distance a b)` ist `(length (- a b))`.

Satz N38 zu P12 ([[ADR-0088]]).

```fuga clean value=5.0
(distance (vec2 1.0 1.0) (vec2 4.0 5.0))
```

## Modell

```python
@typer('distance')
def type_distance(node, t):
    float_vector('distance', node, t, 2)
    return FLOAT


@form('distance')
def eval_distance(node, env, run):
    a, b = library_values('distance', node, env, run)
    return length(paired('-', a, b))
```
