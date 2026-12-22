---
type: rule
id: LIB-50
title: "`take`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-50 `take`

> `(take xs n)` sind die ersten `n` Elemente von `xs`, alle, wenn es weniger sind, und keines, wenn `n` kleiner als 1 ist.

Satz N50 zu P15 ([[ADR-0088]]).

```fuga clean value=[1|2]
(take [1 2 3] 2)
```

```fuga clean value=[1|2|3]
(take [1 2 3] 5)
```

```fuga clean value=[]
(take [1 2 3] 0)
```

Einen Wert auf der GPU sieht der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(take [1 2 3] (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

## Modell

```python
list_signature('take', [LIST_T, INT], LIST_T)


@form('take')
def eval_take(node, env, run):
    xs, n = [evaluate(a, env, run) for a in node.items[1:]]
    one_kind('take', (n,), ('Int',))
    return Items(elements(xs, node)[:max(n, 0)])
```
