---
type: rule
id: LIB-48
title: "`update-where`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-48 `update-where`

> `(update-where xs p f)` ersetzt in `xs` jedes Element `x`, für das `p` wahr ist, durch `(f x)`.

Satz N48 zu P15 ([[ADR-0088]]).

```fuga clean value=[1|20|30]
(update-where [1 2 3] (fn [x] (< 1 x)) (fn [x] (* x 10)))
```

## Modell

```python
list_signature('update-where', [LIST_T, TEST_T, fn_type([T], T)], LIST_T)


@form('update-where')
def eval_update_where(node, env, run):
    xs, p, f = [evaluate(a, env, run) for a in node.items[1:]]
    chosen = [truth(call(p, [x], run, node), f'der Delegate von update-where in Zeile {node.line}') for x in elements(xs, node)]
    return Items(call(f, [x], run, node) if c else x for x, c in zip(elements(xs, node), chosen))
```
