---
type: rule
id: DATA-35
title: "`distinct`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-35 `distinct`

> `(distinct xs)` ist die Liste der Elemente von `xs`, vor denen kein gleiches steht, in ihrer Folge.

Satz N85 zu P20 ([[ADR-0112]]).

```fuga clean value=["rot"|"blau"]
(distinct ["rot" "blau" "rot"])
```

0.0 und -0.0 sind gleich ([[NUM-17]]), und das erste bleibt:

```fuga clean value=[0.0]
(distinct [0.0 -0.0])
```

```fuga clean value=[-0.0]
(distinct [-0.0 0.0])
```

## Modell

```python
data_signature('distinct', [LIST_T], LIST_T, [('Eq', 't')])


@form('distinct')
def eval_distinct(node, env, run):
    (xs,) = library_values('distinct', node, env, run)
    out = []
    for x in elements(xs, node):
        if not any(is_equal(y, x) for y in out):
            out.append(x)
    return Items(out)
```
