---
type: rule
id: LIB-55
title: "`find-last`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-55 `find-last`

> `(find-last xs p)` ist `(Some x)` mit dem letzten Element `x`, für das `p` wahr ist, und sonst `(None)`.

Satz N55 zu P15 ([[ADR-0088]]).

```fuga clean value=4
(or-else (find-last [1 2 3 4] (fn [x] (< 2 x))) 0)
```

```fuga clean value=3
(or-else (find-last [1 2 3 4] (fn [x] (< x 4))) 0)
```

## Modell

```python
list_signature('find-last', [LIST_T, TEST_T], option(T))


@form('find-last')
def eval_find_last(node, env, run):
    xs, p = [evaluate(a, env, run) for a in node.items[1:]]
    return some_or_none(kept_where(elements(xs, node), p, True, run, node)[-1:])
```
