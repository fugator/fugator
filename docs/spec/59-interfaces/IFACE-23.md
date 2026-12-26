---
type: rule
id: IFACE-23
title: "Records ordnen"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# IFACE-23 Records ordnen

> `(derive Ord T)` ordnet zwei Records nach dem ersten Feld, in dem einer vor dem anderen steht.

Satz N53 zu P11 ([[ADR-0112]]).

```fuga clean value=true
(defrecord V (a Int) (b Int))
(derive Ord V)
(< (V :a 1 :b 9) (V :a 2 :b 0))
```

```fuga clean value=false
(defrecord V (a Int) (b Int))
(derive Ord V)
(< (V :a 2 :b 0) (V :a 1 :b 9))
```

```fuga clean value=true
(defrecord V (a Int) (b Int))
(derive Ord V)
(< (V :a 1 :b 0) (V :a 1 :b 9))
```

Gleiche stehen nicht voreinander:

```fuga clean value=false
(defrecord V (a Int) (b Int))
(derive Ord V)
(< (V :a 1 :b 0) (V :a 1 :b 0))
```

Die Folge der Felder ist die ihrer Definition, nicht die des Aufrufs ([[REC-10]]):

```fuga clean value=true
(defrecord V (a Int) (b Int))
(derive Ord V)
(< (V :b 9 :a 1) (V :b 0 :a 2))
```

## Modell

```python
IN_THEIR_ORDER = []                # functions(a, b) -> the parts of a and those of b by whose first difference they stand in their order, for values that are no numbers and no times; None where not theirs (chapter 85)


def ordered_by(original):
    """< at the values of the types with Ord: at a number or a time as before (NUM-07, TIME-05)."""
    def apply(a, b):
        parts = parts_in_order(a, b)
        return original(a, b) if parts is None else first_differing(*parts, is_less)
    return apply


def parts_in_order(a, b):
    return next((got for got in (f(a, b) for f in IN_THEIR_ORDER) if got is not None), None)


number_of_arguments, less = OPERATORS['<']
OPERATORS['<'] = (number_of_arguments, ordered_by(less))


def is_less(a, b):
    return apply_operator('<', [a, b])


def first_differing(xs, ys, before):
    """By the first place at which one stands before the other."""
    for x, y in zip(xs, ys):
        if before(x, y) or before(y, x):
            return before(x, y)
    return False


NUMBERS = {}              # the records with Ord of the program that computes a tick, and the cases of its enums with it: name -> the number of the case in defenum, None for a record


@functools.lru_cache(maxsize=32)
def numbers_in(trees):
    facts = typing(gather(trees)).facts
    derived, found = facts.notes['derived']['Ord'], defined_in(facts)
    return {name: list(found.enums[found.cases[name]][1]).index(name) if name in found.cases else None
            for name in list(derived) + [c for c, enum in found.cases.items() if enum in derived]}


def know_numbers(trees, env):
    NUMBERS.update(numbers_in(tuple(trees)))


DEFINED.append(know_numbers)


def fields_in_order(a, b):
    if isinstance(a, Record) and isinstance(b, Record) and a.name == b.name and a.name in NUMBERS:
        return [v for f, v in a.fields], [v for f, v in b.fields]
    return None


IN_THEIR_ORDER.append(fields_in_order)
```
