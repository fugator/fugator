---
type: rule
id: DATA-15
title: "`group-by`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-15 `group-by`

> `(group-by xs f)` ist die Map, die zu jedem Schlüssel `(f x)` die Liste der Elemente `x` von `xs` mit diesem Schlüssel hält, in der Folge von `xs`.

Satz N36 zu P9 ([[ADR-0112]]). `f` läuft je Element einmal.

```fuga clean value=[2|4]
(or-else (get (group-by [1 2 3 4] (fn [n] (mod n 2))) 0) (list Int))
```

```fuga clean value=0
(count (entries (group-by (list Int) (fn [n] n))))
```

Was `(f x)` gibt, ist ein Schlüssel ([[DATA-08]]):

```fuga finding=E-TYP-02@1
(count (entries (group-by [1.5 2.5] (fn [x] x))))
```

`f` ist ein Delegate wie der von `filter`, also ohne eigenen Zustand ([[COLL-30]]):

```fuga finding=E-REIN-01@1
(count (entries (group-by [1 2] (fn [n] (prev n 0)))))
```

## Modell

```python
GROUP_BY = Signature('group-by', [LIST_T, fn_type([T], K_T)], {}, map_of(K_T, LIST_T), {'t': T, 'k': K_T})
LIST_CALLS['group-by'] = GROUP_BY
library_calls('group-by')


@typer('group-by')
def type_group_by(node, t):
    got = typed_list_call(node, t)
    if got != ANY:
        key(got.args[0], node, t)
    return got


@form('group-by')
def eval_group_by(node, env, run):
    xs, f = data_values('group-by', node, env, run)
    groups = {}                                          # a dict keeps the order in which its keys came first (DATA-14)
    for x in elements(xs, node):
        groups.setdefault(as_key(call(f, [x], run, node), list(groups), node), []).append(x)
    return MapValue(tuple((k, Items(group)) for k, group in groups.items()))
```
