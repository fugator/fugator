---
type: rule
id: LIB-47
title: "`remove-where`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-47 `remove-where`

> `(remove-where xs p)` ist die Liste der Elemente von `xs`, für die `p` falsch ist, in ihrer Folge.

Satz N47 zu P15 ([[ADR-0088]]). Auf Pools geht es nicht; dort schreibt man `filter` ([[64-collections]]).

```fuga clean value=[1|3]
(remove-where [1 2 3 4] (fn [x] (= (mod x 2) 0)))
```

## Modell

```python
list_signature('remove-where', [LIST_T, TEST_T], LIST_T)


@form('remove-where')
def eval_remove_where(node, env, run):
    xs, p = [evaluate(a, env, run) for a in node.items[1:]]
    return Items(kept_where(elements(xs, node), p, False, run, node))
```
