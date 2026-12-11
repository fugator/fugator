---
type: rule
id: COLL-18
title: "count zählt die belegten Plätze"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-18 `count` zählt die belegten Plätze

> `count` zählt die belegten Plätze.

Der zweite Satz von Z9 ([[ADR-0052]]):

```fuga clean value=2
(count (append (pool Int :capacity 4 :domain :cpu) [7 8]))
```

```fuga clean value=0
(count (pool Int :capacity 4 :domain :cpu))
```

Über eine Liste zählt `count` die Elemente:

```fuga clean value=3
(count [4 5 6])
```

## Modell

```python
@form('count')
def eval_count(node, env, run):
    return len(aggregated(node, env, run)[0])
```
