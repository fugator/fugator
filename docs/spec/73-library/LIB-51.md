---
type: rule
id: LIB-51
title: "`take-last`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-51 `take-last`

> `(take-last xs n)` sind die letzten `n` Elemente von `xs`, alle, wenn es weniger sind, und keines, wenn `n` kleiner als 1 ist.

Satz N51 zu P15 ([[ADR-0088]]).

```fuga clean value=[2|3]
(take-last [1 2 3] 2)
```

```fuga clean value=[1|2|3]
(take-last [1 2 3] 5)
```

```fuga clean value=[]
(take-last [1 2 3] -1)
```

```fuga clean value=[3]
(take-last [1 2 3] 1)
```

```fuga clean value=[5]
(take-last [5] 1)
```

Einen Wert auf der GPU sieht der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(take-last [5] (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

## Modell

```python
list_signature('take-last', [LIST_T, INT], LIST_T)


@form('take-last')
def eval_take_last(node, env, run):
    xs, n = [evaluate(a, env, run) for a in node.items[1:]]
    one_kind('take-last', (n,), ('Int',))
    found = elements(xs, node)
    return Items(found[len(found) - n:] if 0 < n < len(found) else found if n > 0 else [])
```
