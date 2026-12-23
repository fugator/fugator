---
type: rule
id: LIB-14
title: "`min`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-14 `min`

> `(min a b)` ist `b`, wenn `(< b a)` gilt oder `a` NaN ist, und sonst `a`.

Satz N14 zu P4 ([[ADR-0088]]). Bei Gleichstand kommt das erste Argument heraus, wie bei `min-of` ([[COLL-62]]). `min` nimmt zwei Werte eines Typs, an dem `<` rechnet; NaN rechnet das Modell nicht (Kasten `non-finite` in [[20-expressions]]).

```fuga clean value=1
(min 1 2)
```

```fuga clean value=2.5
(min 4 2.5)
```

```fuga finding=E-AUFRUF-01@1
(min 1 2 3)
```

An einem Typ, dessen `<` nur die Bibliothek kennt, hält das Modell an, wie an `(< true false)`:

```fuga clean open=library
(min true false)
```

## Modell

```python
def type_two(head, node, t):
    """min and max: two values of one type that have < (LIB-14, LIB-15), per component over vectors (LIB-33)."""
    return library_typed(head, node, t, 2, 2, lambda args: smaller_or_larger(head, args[0], args[1], node, t))


def smaller_or_larger(head, a, b, node, t):
    A, B = seen(a, t), seen(b, t)
    if any(isinstance(x, Con) and x.name in COMPONENTWISE for x in (A, B)):
        return waiting_type(node, t, (a, b), lambda: in_table(head, a, b, node, t))
    if not alike((a, b), node, t):
        return beside(a, b, t)
    ordering(a, node, t)
    return a


def two(head):
    def apply(a, b):
        parts = (components(a), components(b))
        if parts != (None, None):
            return per_component(head, a, b)
        return SCALAR[head](a, b)
    return apply


@form('min')
@form('max')
def eval_two(node, env, run):
    head = node.items[0].text
    return two(head)(*library_values(head, node, env, run))


TYPERS['min'] = TYPERS['max'] = lambda node, t: type_two(node.items[0].text, node, t)
SCALAR['min'] = lambda a, b: b if is_less(b, a) or a != a else a
```
