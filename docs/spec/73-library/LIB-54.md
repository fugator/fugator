---
type: rule
id: LIB-54
title: "`find`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-54 `find`

> `(find xs p)` ist `(Some x)` mit dem ersten Element `x`, für das `p` wahr ist, und sonst `(None)`.

Satz N54 zu P15 ([[ADR-0088]]), nach der entschiedenen Zeile „Suche … `Option`“.

```fuga clean value=3
(or-else (find [1 2 3 4] (fn [x] (< 2 x))) 0)
```

```fuga clean value=0
(or-else (find [1 2] (fn [x] (< 5 x))) 0)
```

## Modell

```python
list_signature('find', [LIST_T, TEST_T], option(T))


@form('find')
def eval_find(node, env, run):
    xs, p = [evaluate(a, env, run) for a in node.items[1:]]
    return some_or_none(kept_where(elements(xs, node), p, True, run, node))
```
