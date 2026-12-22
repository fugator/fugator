---
type: rule
id: DATA-20
title: "`sort-by`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-20 `sort-by`

> `(sort-by xs f)` ist die Liste `xs`, aufsteigend nach `(f x)` geordnet; Elemente, von denen keines vor dem anderen steht, behalten ihre Folge.

Satz N38 zu P10 ([[ADR-0112]]).

```fuga clean value=[1|2|3]
(sort-by [3 1 2] (fn [n] n))
```

```fuga clean value=[3|2|1]
(sort-by [3 1 2] (fn [n] (- n)))
```

Gleiche Schlüssel behalten ihre Folge; 31 verlässt sich darauf:

```fuga clean value=["b2"|"a1"|"b1"]
(sort-by ["b2" "a1" "b1"] (fn [s] (graphemes s)))
```

```fuga clean value=["Zoo"|"anna"|"Öl"]
(sort-by ["Zoo" "anna" "Öl"] (fn [s] s))
```

```fuga finding=E-TYP-07@1
(count (sort-by 3 (fn [n] n)))
```

## Modell

```python
data_signature('sort-by', [LIST_T, fn_type([T], K_T)], LIST_T, [('Ord', 'k')])


def sorted_by(xs, keys):
    """The elements in the order of their keys; those of which neither key stands before the other keep theirs."""
    out = []
    for x, k in zip(xs, keys):
        place = len(out)
        while place and is_less(k, out[place - 1][1]):
            place -= 1
        out.insert(place, (x, k))
    return Items(x for x, k in out)


@form('sort-by')
def eval_sort_by(node, env, run):
    xs, f = library_values('sort-by', node, env, run)
    return sorted_by(elements(xs, node), [call(f, [x], run, node) for x in elements(xs, node)])
```
