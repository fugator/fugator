---
type: rule
id: DATA-24
title: "`reverse`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-24 `reverse`

> `(reverse xs)` ist die Liste `xs` in umgekehrter Folge.

Satz N82 zu P19 ([[ADR-0112]]).

```fuga clean value=[3|2|1]
(reverse [1 2 3])
```

```fuga clean value=[]
(reverse (list Int))
```

```fuga finding=E-TYP-07@1
(count (reverse "Anna"))
```

## Modell

```python
data_signature('reverse', [LIST_T], LIST_T)


@form('reverse')
def eval_reverse(node, env, run):
    (xs,) = library_values('reverse', node, env, run)
    return Items(elements(xs, node)[::-1])
```
