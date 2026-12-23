---
type: rule
id: LIB-08
title: "`(- x)` negiert"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-08 `(- x)` negiert

> `(- x)` ist die Negation von `x`.

Satz N8, die Antwort A auf Karte 5 ([[ADR-0088]]). Eine `Float` bekommt das andere Vorzeichen, auch die Null; ein Vektor wird je Komponente negiert ([[LIB-33]]), eine `Duration` nach [[TIME-05]].

```fuga clean value=-0.0
(- 0.0)
```

```fuga clean value=2.0
(let [v (- (vec2 1.0 -2.0))]
  v.y)
```

Was `-` an einem Parameter tut, sagt der Typ, den ihm sein Gebrauch gibt ([[TYPE-02]]):

```fuga clean value=2.0
(let [f (fn [x] (- x))
      v (f (vec2 1.0 -2.0))]
  v.y)
```

Was die Tabelle der Bibliothek nicht nennt, negiert `-` nicht (W2):

```fuga finding=E-TYP-09@1
(- (first [1 2]))
```

Über einem Raster negiert `-` jeden Texel; einen Texel, der keine Zahl und kein Typ der Tabelle ist, kennt das Modell dort nicht (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(- (generate (rel 1.0) (fn [p] true)))
```

Den Namen `neg` gibt dieses Paket nicht; an ihm hält das Modell an (W4):

```fuga clean open=library
(neg 5)
```

`-` mit einem Argument rechnet nur über Zahlen und die Typen der Bibliothek, für die ein Satz es sagt:

```fuga finding=E-TYP-09@1
(- true)
```

Was falsch ist, hat einen Befund: `(- 1)` ist ein `Int` und kein `Bool`, und was `(- true)` ergibt, weiß der Prüfer nicht ([[TYPE-30]]):

```fuga finding=E-TYP-09@1
(not (- 1))
```

```fuga finding=E-TYP-09@1
(let [a (- true)]
  (+ 1 a))
```

## Modell

```python
NEGATIONS = []            # functions(value) -> its negation for a value of the library, None where not theirs (LIB-33, 74-time)
NEGATION_TYPES = []       # functions(type) -> True for a type of the library that - negates (LIB-33, 74-time)


def negated(x):
    """The negation: of an Int as LIB-09 says, of a Float the same number with the other sign, of a value of the
    library as the library says."""
    for f in NEGATIONS:
        got = f(x)
        if got is not None:
            return got
    if is_int(x):
        return negated_int(x)
    if isinstance(x, float):
        return -x
    not_modelled('raster-signatures', f'- mit {show_value(x)}')


def minus(*args):
    return negated(args[0]) if len(args) == 1 else from_left('-')(*args)


def type_minus(head, node, args, t):
    if len(args) > 1:
        return typed_from_left(head, node, args, t)
    a = seen(args[0], t)
    if plain(a):
        return waiting_type(node, t, args, lambda: type_minus(head, node, args, t), results=[own_result(sig, node, t) for sig in own_signatures('-', 1, t)])
    own = own_type(head, args, node, t)                   # the program itself may write - for its types (84-own-signs)
    if own is not None:
        return own
    if not from_library(a):
        return args[0] if t.expect(t.var(node.line, number=True), args[0], node.items[1], '-') else ANY
    if any(negates(a) for negates in NEGATION_TYPES):
        return a
    return mismatched('-', a, node.items[1], t)


OPERATORS['-'] = lifted('-', MANY['-'], minus)
OPERATOR_TYPES['-'] = type_minus
```
