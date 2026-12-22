---
type: rule
id: MATH-11
title: "`atan2`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Der Prüfer prüft die Typen; im Lauf gibt das Modell die Werte aus [[MATH-22]] und [[MATH-16]] und hält sonst an [[NR-77]] an."
---
# MATH-11 `atan2`

> `(atan2 y x)` ist der Winkel im Bogenmaß von der positiven x-Achse zum Punkt (x, y), größer als −π und höchstens π.

Satz N10 zu Karte 1, W1 und P5 ([[ADR-0107]]), mit der Antwort A der Karte 1. Erst kommt `y`, dann `x`, wie in C, WGSL und GLSL. Unter der Antwort 1 von [[NR-77]] wäre `(atan2 1.0 1.0)` 0.78539819.

```fuga clean open=NR-77
(atan2 1.0 1.0)
```

Auch auf der positiven x-Achse hält das Modell an: Ob die Null dort ein Vorzeichen trägt, ist ein Bit (W1).

```fuga clean open=NR-77
(atan2 0.0 2.0)
```

Wo der Winkel feststeht, sagen es [[MATH-22]] und [[MATH-16]]:

```fuga clean value=3.1415927410125732
(atan2 0.0 -1.0)
```

```fuga finding=E-AUFRUF-01@1
(atan2 1.0)
```

## Modell

```python
TYPERS['atan2'] = lambda node, t: floats('atan2', node, t, 2)


def angle_to(y, x, node):
    """(atan2 y x): where a sentence says the angle, that; otherwise its bits are open (NR-77)."""
    for known in (at_origin, on_negative_axis):
        if known(y, x) is not None:
            return known(y, x)
    bits_open('atan2', node, y, x)


@form('atan2')
def eval_atan2(node, env, run):
    return angle_to(*library_values('atan2', node, env, run), node)
```
