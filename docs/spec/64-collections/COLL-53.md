---
type: rule
id: COLL-53
title: "mean teilt die Summe durch die Zahl der Elemente"
status: decided
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
---
# COLL-53 `mean` teilt die Summe durch die Zahl der Elemente

> `mean` teilt die Summe, die es wie `sum` Stufe für Stufe bildet, durch die Zahl der Elemente.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`mean` teilt diese Summe durch die Zahl der Elemente.“, aus [[ADR-0052]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

N20 ([[ADR-0052]], P7); „diese Summe“ ist die aus [[COLL-52]]. Über `Int` wird zur Null hin gerundet wie jede Division zweier `Int` ([[NUM-13]]):

```fuga clean value=1
(mean (list 1 2) :else 0)
```

```fuga clean value=-1
(mean (list -1 -2) :else 0)
```

```fuga clean value=1.5
(mean (list 1.0 2.0) :else 0.0)
```

## Modell

```python
@form('mean')
def eval_mean(node, env, run):
    vs, otherwise = aggregated(node, env, run)
    if not vs:
        return otherwise
    total = tree(vs, lambda a, b: apply_operator('+', [a, b]))
    part = INSIDE.get(type(total), lambda v: v)(total)                # LIB-34: the number beside a vector has the type of its components
    return apply_operator('/', [total, type(part)(len(vs)) if isinstance(part, (int, float)) else len(vs)])
```
