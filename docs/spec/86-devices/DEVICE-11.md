---
type: rule
id: DEVICE-11
title: "Wie Argumente einen Typ füllen"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-11 Wie Argumente einen Typ füllen

> Die Argumente einer Nachricht füllen den Typ der Reihe nach: ein Vektor und ein Record je Feld, eine Liste, bis nichts mehr da ist.

Satz N11 zu P1 ([[ADR-0124]]). Eine `Color` füllen die vier Zahlen ihrer Kanäle, `r`, `g`, `b` und `a` ([[LIB-42]]).

```pycon
>>> trees = read('''(defrecord Person (id Int) (pos Vec2))
... (OscIn boden :port 9000 :out [(leute (List Person) :init (list Person)) (farbe Color :init (rgb 0.0 0.0 0.0))])''')
>>> [str(v) for name, v in delivered(trees, '/leute', [1, 0.25, 0.5, 2, 0.75, 0.5])]
['[(Person :id 1 :pos (0.25 0.5))|(Person :id 2 :pos (0.75 0.5))]']
>>> [str(v) for name, v in delivered(trees, '/leute', [])]
['[]']
>>> [str(v) for name, v in delivered(trees, '/farbe', [1.0, 0.5, 0.25, 1.0])], delivered(trees, '/farbe', [1.0, 0.5, 0.25])
(['(1.0 0.5 0.25 1.0)'], [])
```

## Modell

```python
def filled(typ, args, found):
    """(the value of this type that the first of the arguments give, the arguments after them); None where they do not fit."""
    name = text_of(typ)
    if name in found.records:
        parts = filled_in_order([f[1] for f in found.records[name][1]], args, found)
        return parts and (Record(name, tuple(zip([f[0].text for f in found.records[name][1]], parts[0]))), parts[1])
    if is_call(typ):                                      # a list, until nothing is left
        items = []
        while args:
            one = filled(typ.items[1], args, found)
            if one is None or len(one[1]) == len(args):
                return None
            items.append(one[0])
            args = one[1]
        return Items(items), args
    if name in NUMBERS:
        n, kind = NUMBERS[name]
        parts = filled_in_order([Atom(kind, 0)] * n, args, found)
        return parts and ((Color if name == 'Color' else Vector)(tuple(parts[0])), parts[1])
    value = as_kind(args[0], name) if args else None
    return None if value is None else (value, args[1:])


def filled_in_order(types, args, found):
    """(the values of these types, each from the arguments the one before left, what is left); None where they do not fit."""
    values = []
    for typ in types:
        one = filled(typ, args, found)
        if one is None:
            return None
        values.append(one[0])
        args = one[1]
    return values, args


def all_filled(types, args, found):
    """The values where the arguments fill the types and none is left (DEVICE-12)."""
    parts = filled_in_order(types, args, found)
    return None if parts is None or parts[1] else tuple(parts[0])
```
