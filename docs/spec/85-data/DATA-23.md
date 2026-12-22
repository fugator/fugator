---
type: rule
id: DATA-23
title: "`sort`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-23 `sort`

> `(sort xs)` ist `(sort-by xs (fn [x] x))`.

Satz N81 zu P19 ([[ADR-0112]]). Absteigend schreibt man `(reverse (sort xs))`.

```fuga clean value=[1|2|3]
(sort [3 1 2])
```

```fuga clean value=["bar"|"hof"]
(sort ["hof" "bar"])
```

```fuga clean value=[3|2|1]
(reverse (sort [3 1 2]))
```

```fuga finding=E-TYP-12@1
(count (sort [(vec2 1.0 0.0)]))
```

## Modell

```python
data_signature('sort', [LIST_T], LIST_T, [('Ord', 't')])


@form('sort')
def eval_sort(node, env, run):
    (xs,) = library_values('sort', node, env, run)
    return sorted_by(elements(xs, node), elements(xs, node))
```
