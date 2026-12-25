---
type: rule
id: STEREO-50
title: "Genaue Faktoren"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-50 Genaue Faktoren

> Diese Faktoren sind das genaue Ergebnis, gerundet zur nächsten `Float`.

Satz N50 ([[ADR-0161]]), wie das k einer Kamera ([[CAM-11]]). Diese Faktoren sind die aus [[STEREO-48]] und [[STEREO-49]]. Wer den Winkel erst als `Float` rechnet, bekommt ganz rechts links nicht 0, sondern einen Rest:

```fuga clean value=-4.371138828673793e-08
(cos (* 0.5 pi))
```

```pycon
>>> on_the_circle(1.0, 1, 4), on_the_circle(-1.0, 1, 4)
((0.0, 1.0), (1.0, 0.0))
```

## Modell

```python
def on_the_circle(p, shift, parts):
    """(cos x, sin x) for x = (p + shift)·π/parts, exactly rounded."""
    num, den = p.as_integer_ratio()

    def of(k):
        return exactly_rounded('pan', lambda one: circle((num + shift * den) * pi_at(one) // (parts * den), one)[k])
    return of(0), of(1)
```
