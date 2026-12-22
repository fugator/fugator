---
type: rule
id: DATA-31
title: "`set-at`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-31 `set-at`

> `(set-at xs i x)` ist die Liste `xs` mit `x` am Platz `i`.

Satz N46 zu P15 ([[ADR-0112]]).

```fuga clean value=[10|5|30]
(set-at [10 20 30] 1 5)
```

```fuga finding=E-TYP-09@1
(count (set-at [10 20 30] 1 "a"))
```

## Modell

```python
data_signature('set-at', [LIST_T, INT, T], LIST_T)


@form('set-at')
def eval_set_at(node, env, run):
    xs, i, x = library_values('set-at', node, env, run)
    return Items(x if k == i else y for k, y in enumerate(elements(xs, node)))
```
