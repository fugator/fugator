---
type: rule
id: LIB-36
title: "`dot`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-36 `dot`

> `(dot a b)` ist die Summe der Produkte je Komponente, von `x` an addiert, jedes Produkt und jede Summe einzeln gerundet.

Satz N36 zu P12 ([[ADR-0088]]): ohne verschmolzenes Multiplizieren, damit es „auf das Bit“ gilt ([[ZS-10]]).

```fuga clean value=11.0
(dot (vec2 1.0 2.0) (vec2 3.0 4.0))
```

```fuga clean value=11
(dot (ivec2 1 2) (ivec2 3 4))
```

```fuga finding=E-TYP-09@1
(dot (vec2 1.0 2.0) (vec3 1.0 2.0 3.0))
```

```fuga finding=E-TYP-09@1
(dot 1.0 2.0)
```

Eine Liste ist kein Vektor, sondern eine Sammlung, wo ein Element erwartet wird ([[COLL-03]]):

```fuga finding=E-TYP-06@1
(dot [1.0 2.0] [3.0 4.0])
```

```fuga finding=E-TYP-06@1
(length [1.0 2.0])
```

```fuga finding=E-AUFRUF-01@1
(dot (vec2 1.0 2.0) (vec2 1.0 2.0) (vec2 1.0 2.0))
```

Ein Argument, das kein Typ neben einem anderen haben darf, ist falsch, was das andere auch wird; das meldet der Prüfer auch in einem `fn`, den niemand benutzt ([[FN-09]]):

```fuga finding=E-TYP-09@1
(let [f (fn [y] (dot 1.0 y))]
  1)
```

```fuga finding=E-TYP-09@1
(let [f (fn [y] (distance y 1.0))]
  1)
```

```fuga clean value=1
(let [f (fn [y] (dot (ivec2 1 2) y))]
  1)
```

```fuga clean value=1
(let [f (fn [y] (distance y (vec3 1.0 2.0 3.0)))]
  1)
```

Wo der Prüfer den Typ nicht kennt, hält das Modell bei zwei verschiedenen an, wie in [[LIB-33]]:

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (dot p.uvw (vec2 1.0 1.0))))
```

Passen die zwei Vektoren nicht zueinander, zählt für das Ergebnis von `dot` der erste ([[TYPE-27]], [[TYPE-30]]), hier also ein `Float`, den `mod` nicht nimmt:

```fuga finding=E-TYP-09@1,E-TYP-09@2
(let [d (dot (vec2 1.0 2.0) (ivec2 1 2))]
  (mod d 2))
```

## Modell

```python
library_calls('dot', 'length', 'distance', 'normalize')


@typer('dot')
def type_dot(node, t):
    return library_typed('dot', node, t, 2, 2, lambda args: dot_type(args, node, t), lambda k, x: x in (VEC2, VEC3, IVEC2, IVEC3))


def dot_type(args, node, t):
    if any_of('dot', args, node, t):
        return ANY
    if wrong_ones(args, node, t, lambda k, x: x in (VEC2, VEC3, IVEC2, IVEC3)):
        return ANY
    alike(args, node, t)
    return COMPONENTWISE[seen(args[0], t).name][0]


def dot(a, b):
    one_kind('dot', (a, b), ('Vec2', 'Vec3', 'IVec2', 'IVec3'))     # the type of p in a delegate the checker does not know
    products = [BASE['*'](x, y) for x, y in zip(components(a), components(b))]
    total = products[0]
    for p in products[1:]:
        total = BASE['+'](total, p)
    return total


@form('dot')
def eval_dot(node, env, run):
    return dot(*library_values('dot', node, env, run))


def float_vector(head, node, t, count):
    """length, distance and normalize take a Vec2 or a Vec3: the type of the vector, or any type."""
    return library_typed(head, node, t, count, count, lambda args: vector_type(head, args, node, t), lambda k, x: x in (VEC2, VEC3))


def vector_type(head, args, node, t):
    if any_of(head, args, node, t):
        return ANY
    if wrong_ones(args, node, t, lambda k, x: x in (VEC2, VEC3)):
        return ANY
    if len(args) == 2:
        alike(args, node, t)
    return seen(args[0], t)
```
