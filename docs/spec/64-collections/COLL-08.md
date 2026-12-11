---
type: rule
id: COLL-08
title: "Wo eine Seq gespeichert wird"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`stored` unten, über `STORING` in [[40-state]] aus `eval_prev` in [[PREV-02]] gerufen; der Prüfer liest es am `prev` (`collection_kind` in [[64-collections]])"
---
# COLL-08 Wo eine `Seq` gespeichert wird

> Eine `Seq` wird erst gespeichert, wo sie in einem `prev`, einem `send` oder einem Feld landet.

Der erste Satz von Z10 ([[ADR-0052]]). Wo die Folge gespeichert wird, wird sie zur Liste, auf der CPU von selbst (kern 5.1). Die Zelle hält sie von Tick zu Tick:

```fuga clean value=[0|1|2|3],[0|1|2|3],[0|1|2|3]
(let [xs (prev xs (range 4))]
  xs)
```

Darum darf ein `for-each` über die gespeicherte Liste einen `:key` tragen, über die Folge selbst nicht ([[COLL-13]]):

```fuga clean value=[9|9|9],[0|1|2]
(let [xs (prev xs (range 3))]
  (for-each [x xs :key x] (prev x 9)))
```

Auch eine Folge in einer Liste, die in einem `prev` landet, ist dort gespeichert, und `append` hängt an sie an ([[NR-71]]):

```fuga clean value=[[0|1|9]],[[0|1|9]]
(let [xs (prev xs [(range 2)])]
  (for-each [s xs] (append s [9])))
```

Felder kennt das Modell nicht (Kasten `records` in [[56-records]]); an einem `send` hält es am Ziel an ([[62-effects]]).

## Modell

Was ein `prev` gibt, ist gespeichert ([[PREV-02]]), mit allem, was darin steht:

```python
def stored(value):
    """What a prev gives, and every list in it: a Seq there is a list."""
    if not isinstance(value, Items):
        return value
    return as_seq(type(value)(stored(v) for v in value), False)


STORING.append(stored)
```
