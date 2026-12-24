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


def with_collection(typ, t, met=()):
    """Is this a list or a map, or does it hold one, in a field, in a payload or behind Some?"""
    typ = resolved(typ)
    if not isinstance(typ, Con) or typ in met:
        return False
    parts = [part for of in PARTS for part in of(typ, t) or ()] + list(typ.args)
    return typ.name in ('List', 'Map') or any(with_collection(part, t, (*met, typ)) for part in parts)


EQUALITY.append(collection_equality)


@rule('DATA-38')
def compared_on_the_gpu(facts):
    """A GPU body compares no value that holds a list or a map: it would read a list without bounded (DATA-46); of a list or
    a map itself, its elements are asked."""
    t = typing(facts)

    def holds(typ):
        typ = resolved(typ)
        return holds(typ.args[-1]) if getattr(typ, 'name', '') in ('List', 'Map') else with_collection(typ, t)
    asked = [lines for interface, _, lines in asked_there(holds, facts) if interface == 'Eq']
    for line in sorted(set().union(*asked)):
        yield Finding('E-GPU-03', line, 'in den Werten, die hier verglichen werden, steckt eine Liste oder eine Map; vor dem Körper vergleichen')
```
