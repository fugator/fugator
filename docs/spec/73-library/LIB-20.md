---
type: rule
id: LIB-20
title: "`sqrt`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-20 `sqrt`

> `(sqrt x)` ist die Quadratwurzel der `Float` `x` nach IEEE 754 in binary32, korrekt gerundet.

Satz N20 zu P7 ([[ADR-0088]]). IEEE 754 verlangt die korrekte Rundung für die Wurzel wie für die Grundrechenarten; damit gilt „auf das Bit“ ([[ZS-10]]). Die Wurzel einer negativen Zahl ist NaN, die von Unendlich Unendlich.

```fuga clean value=1.4142135381698608
(sqrt 2.0)
```

Die 16 ist eine `Float` ([[NUM-08]]):

```fuga clean value=4.0
(sqrt 16)
```

```fuga clean value=NaN
(sqrt -1.0)
```

```fuga clean value=[inf|NaN|NaN|-0.0]
[(sqrt (/ 1.0 0.0)) (sqrt (/ -1.0 0.0)) (sqrt (/ 0.0 0.0)) (sqrt -0.0)]
```

```fuga finding=E-TYP-09@1
(sqrt (Some 1.0))
```

Über einem Vektor rechnet sie je Komponente ([[LIB-33]]), und auch die muss ein `Float` sein:

```fuga finding=E-TYP-09@2
(sqrt
  (ivec2 1 2))
```

```fuga clean value=0.5
(sqrt 0.25)
```

Das Ergebnis ist eine `Float`:

```fuga finding=E-TYP-09@1
(if (sqrt 4.0) 1 2)
```

## Modell

```python
import math


@typer('sqrt', 'floor', 'ceil', 'round', 'fract')
def type_float_one(node, t):
    head = node.items[0].text
    return type_one(head, node, t, lambda a: float_in(a, t, node, head))


@form('sqrt')
@form('floor')
@form('ceil')
@form('round')
@form('fract')
def eval_float_one(node, env, run):
    return one_number(node.items[0].text, node, env, run)


def square_root(x):
    return math.nan if x < 0 else float_result(math.sqrt(x))    # binary64 holds the root exactly enough for one rounding to binary32


SCALAR['sqrt'] = square_root
```
