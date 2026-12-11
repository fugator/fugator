---
type: rule
id: COLL-24
title: "append füllt die niedrigsten freien Plätze"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-24 `append` füllt die niedrigsten freien Plätze

> `append` füllt die niedrigsten freien Plätze in der Reihenfolge der neuen Elemente; die Generation steigt, der Zustand dort beginnt neu, und `(entered?)` ist wahr.

Der vierte Satz von Z9 ([[ADR-0052]]):

```fuga clean value=<5|6|7|_>
(append (pool Int :capacity 4 :domain :cpu) [5 6 7])
```

Hier leert `filter` vom dritten Tick an alle Plätze, und `append` füllt Platz 0 neu. Die Generation dort steigt, und der Zähler des Elements beginnt wieder bei 1:

```fuga clean value=<1|_>,<2|1>,<1|_>,<1|_>
(let [t (+ (prev t -1) 1)
      ps (append (filter (prev ps (pool Int :capacity 2 :domain :cpu)) (fn [p] (< t 2))) [t])]
  (for-each [p ps]
    (let [n (+ (prev n 0) 1)] n)))
```

Und `(entered?)` ist an einem neu gefüllten Platz wahr:

```fuga clean value=<true|_>,<false|true>,<true|_>,<true|_>
(let [t (+ (prev t -1) 1)
      ps (append (filter (prev ps (pool Int :capacity 2 :domain :cpu)) (fn [p] (< t 2))) [t])]
  (for-each [p ps] (entered?)))
```

Ein Element eines anderen Typs passt nicht in den Pool; was dann gilt, sagen die Typen, und das Modell hält an:

```fuga clean open=signatures
(append (pool Int :capacity 2 :domain :cpu) [0.5])
```

## Modell

Der Pool merkt sich, in welcher Reihenfolge seine Plätze belegt wurden; das braucht `:overflow :ring` ([[COLL-26]]).

```python
def filled(pool, news, node):
    """append into a pool: each new element into the lowest empty place, in their order; the generation there rises."""
    places, generations, order = list(pool.places), list(pool.generations), list(pool.filled)
    for v in news:
        if type(v) is not pool.kind:
            not_modelled('signatures', f'append in Zeile {node.line}: {show_value(v)} in einen Pool anderer Art')
        free = [i for i, p in enumerate(places) if p is EMPTY]
        if free:
            i = free[0]
        elif pool.ring and order:
            i = order.pop(0)                             # the place filled longest ago
        else:
            continue                                     # full: the new element is dropped, and the runtime warns
        places[i], generations[i] = v, generations[i] + 1
        order.append(i)
    return type(pool)(tuple(places), tuple(generations), tuple(order), pool.ring)
```
