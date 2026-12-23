---
type: rule
id: DATA-38
title: "Wann eine Liste oder eine Map ein `=` hat"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-38 Wann eine Liste oder eine Map ein `=` hat

> Hat ein Element einer Liste oder ein Wert einer Map kein `=`, hat die Liste oder die Map kein `=`.

Satz N66 zu P13 ([[ADR-0112]]), wie bei den Enums ([[IFACE-08]]). Der Vergleich ist dann `E-TYP-12` ([[IFACE-01]]). An Pools und Kurven hält `=` weiter am Kasten `library` an ([[IFACE-12]], [[DRAW-01]]).

```fuga finding=E-TYP-12@2
(defrecord K (n Int))
(= [(K :n 1)] [(K :n 1)])
```

```fuga finding=E-TYP-12@2
(defrecord K (n Int))
(= {"a" (K :n 1)} {"a" (K :n 1)})
```

```fuga clean value=true
(defrecord L (xs (List Int)))
(derive Eq L)
(= (L :xs [1]) (L :xs [1]))
```

```fuga clean value=true
(= {"a" [1 2]} {"a" [1 2]})
```

## Modell

```python
def collection_equality(whole, node, t):
    """A list has = where its elements have it, a map where its values do; its keys always do."""
    if whole.name not in ('List', 'Map'):
        return None
    inner = seen(whole.args[-1], t)
    answer = True if isinstance(inner, Var) else has_equality(inner, node, t)
    return ONLY_LIBRARY if answer is None else answer


EQUALITY.append(collection_equality)
```
