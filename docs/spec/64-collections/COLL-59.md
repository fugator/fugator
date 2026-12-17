---
type: rule
id: COLL-59
title: "min-of und max-of vergleichen im selben Baum"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-59 `min-of` und `max-of` vergleichen im selben Baum

> `min-of` und `max-of` vergleichen im selben Baum.

Der dritte Satz der Empfehlung zu P7 ([[ADR-0052]]); der Baum ist der aus [[COLL-52]]:

```fuga clean value=1
(min-of [3 1 2] :else 0)
```

```fuga clean value=3
(max-of [3 1 2] :else 0)
```

Am Baum hängt nur, welches von zwei gleichen Elementen herauskommt. Sind sie auch bitweise gleich, ist es dasselbe:

```fuga clean value=1.0
(min-of [2.0 1.0 1.0] :else 0.0)
```

Von zwei gleichen Elementen mit verschiedenen Bits, wie 0.0 und -0.0, kommt das frühere heraus ([[COLL-62]]).

## Modell

```python
def extreme(node, env, run, better):
    """min-of and max-of in the tree of sum (COLL-62 says which of two equal elements wins)."""
    vs, otherwise = aggregated(node, env, run)
    return tree(vs, lambda a, b: pick(a, b, better)) if vs else otherwise


@form('min-of')
def eval_min_of(node, env, run):
    return extreme(node, env, run, 'min')


@form('max-of')
def eval_max_of(node, env, run):
    return extreme(node, env, run, 'max')
```
