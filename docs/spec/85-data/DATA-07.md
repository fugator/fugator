---
type: rule
id: DATA-07
title: "Ein Paar vergleichen, ordnen, mischen"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-07 Ein Paar vergleichen, ordnen, mischen

> Ein Paar hat `Eq`, `Ord`, `Hash` und `Lerp`, wenn beide Teile es haben, und rechnet damit wie ein Record mit den Feldern `first` und `second`.

Satz N67 zu P13 ([[ADR-0112]]). Ein Paar braucht dafür kein `derive`.

```fuga clean value=true
(= (pair 1 "a") (pair 1 "a"))
```

```fuga clean value=1.0
(let [p (lerp (pair 0.0 0.0) (pair 1.0 2.0) 0.5)] p.second)
```

```fuga finding=E-TYP-12@1
(let [p (lerp (pair 0.0 1) (pair 1.0 2) 0.5)] p.first)
```

```pycon
>>> show_value(run_program(read('(sort-by [(pair 2 "a") (pair 1 "b") (pair 1 "a")] (fn [p] p))'), 1)[0])
'[(pair 1 "a")|(pair 1 "b")|(pair 2 "a")]'
```

`Hash` steht am Salz und an `hash` wie an einem Record mit diesen Feldern ([[IFACE-26]]):

```fuga clean value=true
(= (hash (pair 1 "a")) (hash 1 "a"))
```

Hat ein Teil das Interface nicht, hat es auch das Paar nicht:

```fuga finding=E-TYP-12@2
(defrecord K (n Int))
(= (pair 1 (K :n 1)) (pair 1 (K :n 1)))
```

```fuga finding=E-TYP-12@1
(< (pair 1 true) (pair 2 false))
```

## Modell

```python
def of_both(interface):
    """A pair has an interface where both of its parts have it; a number not settled yet has every one."""
    def answer(whole, node, t):
        if whole.name != 'Pair':
            return None
        answers = [isinstance(part, Var) or has(interface, part, node, t) for part in (seen(a, t) for a in whole.args)]
        return False if False in answers else ONLY_LIBRARY if None in answers else True
    return answer


for interface in HAS:
    HAS[interface].append(of_both(interface))


@LESS.append
def pair_less(a, b):
    """The first part first, then the second (IFACE-23)."""
    return first_differing((a.first, a.second), (b.first, b.second)) if isinstance(a, PairValue) else None
```
