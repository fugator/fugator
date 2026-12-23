---
type: rule
id: MATH-35
title: "Zwischen den Ecken mischen"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-35 Zwischen den Ecken mischen

> Zwischen den Ecken wird nach [[FADE-18]] gemischt, erst in x, dann in y, bei `noise3` zuletzt in z, jeweils mit dem Gewicht s der Komponente von `f`, s(t) = `(* (* (* t t) t) (+ (* t (- (* t 6.0) 15.0)) 10.0))`.

Satz N30 zu P10 und P11 ([[ADR-0107]]): die Glättung fünften Grades von Perlin, glatt bis zur zweiten Ableitung, von links gerechnet. `lerp` auf `Float` ist `(+ (* (- 1.0 w) a) (* w b))` ([[FADE-18]]).

```pycon
>>> weight(0.5), weight(0.25)
(0.5, 0.103515625)
```

In der Mitte der Zelle trägt jede Ecke ein Viertel; bei (0.5, 0.5) gibt nur die Ecke (1, 1) etwas, 1 ([[MATH-34]]):

```fuga clean value=0.25
(noise2 (vec2 0.5 0.5))
```

```fuga clean value=0.04640007019042969
(noise2 (vec2 0.25 0.75))
```

```fuga clean value=-0.3017578125
(noise2 (vec2 1.25 0.5))
```

## Modell

```python
def weight(t):
    return f_times(f_times(f_times(t, t), t), f_plus(f_times(t, f_minus(f_times(t, 6.0), 15.0)), 10.0))


def mix_floats(a, b, w):
    """(lerp a b w) on Float (FADE-18)."""
    return f_plus(f_times(f_minus(1.0, w), a), f_times(w, b))


def mixed_corners(values, f):
    for axis, fc in enumerate(f):
        s = weight(fc)
        values = {k: mix_floats(v, values[k[:axis] + (1,) + k[axis + 1:]], s) for k, v in values.items() if k[axis] == 0}
    return values[(0,) * len(f)]
```
