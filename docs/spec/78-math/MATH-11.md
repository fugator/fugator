---
type: rule
id: MATH-11
title: "`atan2`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Der Prüfer prüft die Typen; im Lauf gibt das Modell die Werte aus [[MATH-22]] und [[MATH-16]], sonst den genauen Winkel, gerundet ([[NUM-20]])."
---
# MATH-11 `atan2`

> `(atan2 y x)` ist der Winkel im Bogenmaß von der positiven x-Achse zum Punkt (x, y), größer als −π und höchstens π.

Satz N10 zu Karte 1, W1 und P5 ([[ADR-0107]]), mit der Antwort A der Karte 1. Erst kommt `y`, dann `x`, wie in C, WGSL und GLSL. Das Bit sagt [[NUM-20]].

```fuga clean value=0.7853981852531433
(atan2 1.0 1.0)
```

```fuga clean value=-2.356194496154785
(atan2 -1.0 -1.0)
```

Auf der positiven x-Achse ist er 0.0, mit dem Vorzeichen von `y` ([[NUM-21]]):

```fuga clean value=0.0
(atan2 0.0 2.0)
```

Im Ursprung und auf der negativen x-Achse sagen es [[MATH-22]] und [[MATH-16]]:

```fuga clean value=3.1415927410125732
(atan2 0.0 -1.0)
```

```fuga finding=E-AUFRUF-01@1
(atan2 1.0)
```

## Modell

```python
TYPERS['atan2'] = lambda node, t: floats('atan2', node, t, 2)


def angle_to(y, x):
    """(atan2 y x): where MATH-16 or MATH-22 says the angle, that; otherwise the exact one, rounded."""
    for known in (at_origin, on_negative_axis):
        if known(y, x) is not None:
            return known(y, x)
    return sign_of(y) * settled('atan2', lambda one: angle(fixed(abs(y), one), fixed(x, one), one))


@form('atan2')
def eval_atan2(node, env, run):
    return angle_to(*library_values('atan2', node, env, run))
```
