---
type: rule
id: EACH-05
title: "Die Elemente laufen in der Reihenfolge ihrer Sammlung"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# EACH-05 Die Elemente laufen in der Reihenfolge ihrer Sammlung

> Die Elemente laufen in der Reihenfolge ihrer Sammlung, und das Ergebnis hat diese Reihenfolge: bei Listen nach Index, bei Pools nach Platz, bei Events nach Position; die Wirkungen im Körper folgen ihr (EFFECT-16).

Der erste Satz von Z7 ([[ADR-0052]]). Über eine Liste nach dem Index:

```fuga clean value=[30|10|20]
(for-each [x [3 1 2]] (* x 10))
```

Über einen Pool nach dem Platz, nicht danach, wann ein Platz belegt wurde. Hier wird Platz 0 zuletzt belegt, mit 1, und steht doch vorn; der `fold` sammelt die Elemente des Pools in ihrer Reihenfolge in eine Liste:

```fuga clean value=[1|8|9]
(let [ps (append (pool Int :capacity 3 :domain :cpu) [7 8 9])
      qs (append (filter ps (fn [p] (< 7 p))) [1])]
  (fold (list Int) qs (fn [a q] (append a [q]))))
```

Events kommen aus Ports ([[61-ports]]); dass die Sammlung eines `for-each` Events sind, sieht der Prüfer nicht, und er hält dort an (Kasten `signatures` in [[20-expressions]]). Die Wirkungen im Körper legt das Modell in dieser Reihenfolge ab ([[EFFECT-16]]); über den Pool von eben nach dem Platz, 1, 8 und 9, nicht in der Folge des Belegens:

```pycon
>>> run_ticks(read('(let [ps (append (pool Int :capacity 3 :domain :cpu) [7 8 9])\n      qs (append (filter ps (fn [p] (< 7 p))) [1])]\n  (for-each [q qs] (send q -> r)))'), 1)
[((), [('r', 1, 3), ('r', 8, 3), ('r', 9, 3)])]
```

Ein Beispiel im Körper einer Island steht in [[61-ports]] unter „Senden“.

Steht dort keine Sammlung, ist das `E-TYP-07` ([[COLL-61]]):

```fuga finding=E-TYP-07@1
(for-each [x 5] x)
```

## Modell

```python
def members(collection, node):
    """(position, value) of each element of a collection in its order: of a list by index, of a pool its filled places by place,
    of events by their position in the tick."""
    if isinstance(collection, Pool):
        return [(i, v) for i, v in enumerate(collection.places) if v is not EMPTY]
    if not isinstance(collection, tuple):                # a raster or p, whose type the checker does not know (67-rasters)
        not_modelled('raster-signatures', f'{show_value(collection)} als Sammlung in Zeile {node.line}')
    return list(enumerate(collection))
```
