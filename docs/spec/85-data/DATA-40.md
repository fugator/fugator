---
type: rule
id: DATA-40
title: "`length-of`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-40 `length-of`

> `(length-of c)` ist die Summe der Längen der geraden Stücke der Kurve `c` nach [[DRAW-15]], vom Anfang an addiert, als `Float`.

Satz N69 zu P14 und Karte 6 ([[ADR-0112]]): die Länge, mit der auch `:grow` misst ([[DRAW-60]]), ohne Drehung oder Größe von außen.

```fuga clean value=3.0
(length-of (curve [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 2.0 0.0) (vec2 3.0 0.0)]))
```

Das zweite Beispiel rechnet Stück für Stück in binary32; das Modell zeigt die Zahl mit allen Stellen, das Dokument schrieb sie kurz als 1.9969313:

```fuga clean value=1.9969313144683838
(length-of (curve [(vec2 0.0 0.0) (vec2 0.0 1.0) (vec2 1.0 1.0) (vec2 1.0 0.0)]))
```

Ohne ein volles Stück ([[DRAW-11]]) gibt es nichts zu messen:

```fuga clean value=0.0
(length-of (curve [(vec2 0.0 0.0) (vec2 1.0 0.0)]))
```

```fuga clean value=0.0
(length-of (curve (list Vec2)))
```

```fuga finding=E-TYP-09@1
(length-of 1)
```

## Modell

```python
data_signature('length-of', [Con(CURVE, (T,))], FLOAT)


@form('length-of')
def eval_length_of(node, env, run):
    (c,) = library_values('length-of', node, env, run)
    return ([0.0] + [length for place, width, color, length in stroke_points(c, None, None)])[-1]
```
