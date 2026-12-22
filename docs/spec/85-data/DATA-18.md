---
type: rule
id: DATA-18
title: "`values`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-18 `values`

> `(values m)` ist die Liste der Werte der Map `m`, in der Folge von `(entries m)`.

Satz N88 zu P20 ([[ADR-0112]]).

```fuga clean value=[3|2]
(values {"rot" 3 "blau" 2})
```

```fuga clean value=5
(sum (values {"rot" 3 "blau" 2}))
```

## Modell

```python
data_signature('values', [map_of(K_T, V_T)], list_type(V_T))


@form('values')
def eval_values(node, env, run):
    (m,) = library_values('values', node, env, run)
    return Items(v for k, v in m.entries)
```
