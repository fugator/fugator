---
type: rule
id: COLL-33
title: "filter und iterate sind im Modell über fold geschrieben"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-33 `filter` und `iterate` sind im Modell über `fold` geschrieben

> Im Modell sind `filter` und `iterate` über `fold` geschrieben, `iterate` als `fold` über `(range n)`.

Der zweite Satz von Z12 ([[ADR-0052]]). `filter` behält die Reihenfolge:

```fuga clean value=[3|2]
(filter [3 1 2] (fn [x] (< 1 x)))
```

```fuga clean value=8
(iterate 1 3 (fn [s i] (* s 2)))
```

## Modell

Über einen Pool leert `filter` die Plätze, deren Element die Bedingung nicht erfüllt, und lässt die anderen, wo sie sind, mit ihrer Generation ([[COLL-36]]).

```python
@form('filter')
def eval_filter(node, env, run):
    xs, keep = [evaluate(a, env, run) for a in call_parts(node)[0]]

    def step(kept, m):
        return kept + [m] if truth(call(keep, [m[1]], run, node), f'der Delegate von filter in Zeile {node.line}') else kept
    kept = folded([], members(xs, node), step)
    if isinstance(xs, Pool):
        places = [i for i, v in kept]
        return type(xs)(tuple(v if i in places else EMPTY for i, v in enumerate(xs.places)), xs.fills,
                        tuple(i for i in xs.filled if i in places), xs.ring)
    if isinstance(xs, Events):
        not_modelled('signatures', f'filter in Zeile {node.line} über Events')
    return type(xs)(v for i, v in kept)


@form('iterate')
def eval_iterate(node, env, run):
    start, n, f = [evaluate(a, env, run) for a in call_parts(node)[0]]
    return folded(start, range(steps(node, n, env, run)), lambda s, i: call(f, [s, i], run, node))
```
