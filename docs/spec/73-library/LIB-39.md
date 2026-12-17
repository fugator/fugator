---
type: rule
id: LIB-39
title: "`normalize`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-39 `normalize`

> `(normalize v)` teilt jede Komponente von `v` durch `(length v)`.

Satz N39 zu P12 ([[ADR-0088]]). Ein Nullvektor gibt NaN, und dort hält das Modell an (Kasten `non-finite` in [[20-expressions]]).

```fuga clean value=0.800000011920929
(let [v (normalize (vec2 3.0 4.0))] v.y)
```

```fuga clean open=non-finite
(normalize (vec2 0.0 0.0))
```

```fuga clean value=1.0
(let [v (normalize (vec2 0.0 1.0))] v.y)
```

Die Länge null teilt durch 0.0; NaN rechnet das Modell nicht (Kasten `non-finite` in [[20-expressions]]):

```fuga clean open=non-finite
(let [v (normalize (vec2 0.0 0.0))] v.x)
```

## Modell

```python
@typer('normalize')
def type_normalize(node, t):
    return float_vector('normalize', node, t, 1)


@form('normalize')
def eval_normalize(node, env, run):
    (v,) = library_values('normalize', node, env, run)
    n = length(v)                                      # 0.0 for a zero vector: / stops there (non-finite)
    return like(v, [BASE['/'](c, n) for c in components(v)])
```
