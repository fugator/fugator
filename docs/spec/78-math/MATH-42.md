---
type: rule
id: MATH-42
title: "Grau bleibt grau"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "`hue_turned` in [[MATH-41]] gibt `c` zurück, wo C 0 ist."
---
# MATH-42 Grau bleibt grau

> Mit M = `(max (max r g) b)`, m = `(min (min r g) b)` und C = M − m ist `(shift-hue c k)` gleich `c`, wenn C 0 ist.

Satz N37 zu Karte 3 ([[ADR-0107]]), mit der Antwort A der Karte 3. M, m und C bleiben bei der Drehung; ist C 0, hat die Farbe keinen Farbton, und sie bleibt genau, wie sie ist:

```fuga clean value=[1.0|1.0|1.0|1.0]
(let [c (shift-hue (rgb 1 1 1) 0.1)] [c.r c.g c.b c.a])
```

```fuga clean value=[0.5|0.5|0.5|1.0]
(let [c (shift-hue (rgb 0.5 0.5 0.5) 0.3)] [c.r c.g c.b c.a])
```

```fuga clean value=[0.0|0.0|0.0|0.0]
(let [c (shift-hue (rgba 0.5 0.5 0.5 0.0) 0.3)] [c.r c.g c.b c.a])
```

## Modell

```python
def chroma(r, g, b):
    """M and C."""
    top = SCALAR['max'](SCALAR['max'](r, g), b)
    return top, f_minus(top, SCALAR['min'](SCALAR['min'](r, g), b))
```
