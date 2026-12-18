---
type: rule
id: LIB-49
title: "`flatten`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-49 `flatten`

> `(flatten xss)` hängt die Listen der Liste `xss` in ihrer Folge aneinander.

Satz N49 zu P15 ([[ADR-0088]]).

```fuga clean value=[1|2|3]
(flatten [[1 2] [] [3]])
```

## Modell

```python
list_signature('flatten', [list_type(LIST_T)], LIST_T)


@form('flatten')
def eval_flatten(node, env, run):
    (xss,) = [evaluate(a, env, run) for a in node.items[1:]]
    return Items(x for xs in elements(xss, node) for x in elements(xs, node))
```
