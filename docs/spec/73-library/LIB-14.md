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

An einem Typ ohne `<` ist es `E-TYP-12`, wie an `(< true false)` ([[IFACE-22]]):

```fuga finding=E-TYP-12@1
(min true false)
```

Kennt der Prüfer die Typen beider Werte erst durch den Gebrauch ([[TYPE-02]]), wartet er wie bei `+` ([[LIB-34]]), denn es können Vektoren werden, aber auch jeder andere Typ, an dem `<` rechnet:

```fuga clean value="A"
(let [f (fn [a b] (upper (min a b)))]
  (f "a" "b"))
```

```fuga clean value=1.0
(let [f (fn [a b] (min a b))
      v (f (vec2 1.0 2.0) 1.5)]
  v.x)
```

```fuga finding=E-TYP-12@1
(let [f (fn [a b] (min a b))]
  (f true false))
```

Neben einem Typ ohne `<` ist der Aufruf falsch, was der andere Wert auch wird, also auch in einem `fn`, den niemand benutzt ([[FN-09]]):

```fuga finding=E-TYP-12@1
(let [f (fn [a] (min a true))]
  1)
```

## Modell

```python
def type_two(head, node, t):
    """min and max: two values of one type that have < (LIB-14, LIB-15), per component over vectors (LIB-33)."""
    return library_typed(head, node, t, 2, 2, lambda args: smaller_or_larger(head, args[0], args[1], node, t))


def smaller_or_larger(head, a, b, node, t):
    """The type of (min a b) or (max a b). Beside a type nothing has fixed, which may become a vector, a number waits as
    with + (LIB-34), and so do two of them."""
    A, B = seen(a, t), seen(b, t)
    if any(isinstance(x, Con) and x.name in COMPONENTWISE for x in (A, B)):
        return waiting_type(node, t, (a, b), lambda: in_table(head, a, b, node, t))
    if any(plain(x) for x in (A, B)) and all(plain(x) or numeric(x) for x in (A, B)):
        return waiting_type(node, t, (a, b), lambda: smaller_or_larger(head, a, b, node, t), results=[t.var(node.line)])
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
    return two(head)(*library_values(node, env, run))


TYPERS['min'] = TYPERS['max'] = lambda node, t: type_two(node.items[0].text, node, t)
SCALAR['min'] = lambda a, b: b if is_less(b, a) or a != a else a
```
