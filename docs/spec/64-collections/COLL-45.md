---
type: rule
id: COLL-45
title: "iterate-all liefert alle Stufen samt Startwert"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-45 `iterate-all` liefert alle Stufen samt Startwert

> `iterate-all` liefert eine Liste der n+1 Stufen samt Startwert.

Der vierte Satz von Z11 ([[ADR-0052]]); n ist die Zahl der Schritte, die es macht ([[COLL-11]], [[COLL-43]]):

```fuga clean value=[1|2|4|8]
(iterate-all 1 3 (fn [s i] (* s 2)))
```

```fuga clean value=1
(count (iterate-all 0 0 (fn [s i] s)))
```

Was an `iterate` ohne `:max` gilt, sagt der fünfte Satz von Z11 nicht selbst, sondern P1 Teil 4: [[COLL-44]].

## Modell

```python
@form('iterate-all')
def eval_iterate_all(node, env, run):
    start, n, f = [evaluate(a, env, run) for a in call_parts(node)[0]]
    stages = [start]
    for i in range(steps(node, n, env, run)):
        stages.append(call(f, [stages[-1], i], run, node))
    return items(stages, f'iterate-all in Zeile {node.line}')
```
