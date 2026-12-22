---
type: rule
id: MATH-46
title: "`luma`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-46 `luma`

> `(luma c)` ist 0.2126·r + 0.7152·g + 0.0722·b der gespeicherten Kanäle, von links addiert, jedes Produkt und jede Summe einzeln gerundet.

Satz N41 zu P14 ([[ADR-0107]]): die Leuchtdichte linearer Farben mit den Primärfarben von sRGB und Rec. 709. Auf den gespeicherten Kanälen hat eine halb durchsichtige Farbe die halbe Leuchtdichte, was sie zum Bild beiträgt. Die drei Gewichte sind die `Float` zu ihren Dezimalzahlen, wie Literale ([[NUM-11]]).

```fuga clean value=1.0
(luma (rgb 1 1 1))
```

```fuga clean value=0.2125999927520752
(luma (rgb 1 0 0))
```

```fuga clean value=0.5
(luma (rgba 1.0 1.0 1.0 0.5))
```

```fuga finding=E-TYP-09@1
(luma 0.5)
```

## Modell

```python
TYPERS['luma'] = lambda node, t: typed_call('luma', node, t, (COLOR,), FLOAT)
LUMA = tuple(float_result(w, 'luma') for w in (0.2126, 0.7152, 0.0722))


@form('luma')
def eval_luma(node, env, run):
    (c,) = library_values('luma', node, env, run)
    total = f_times(LUMA[0], c.channels[0])
    for w, x in zip(LUMA[1:], c.channels[1:]):
        total = f_plus(total, f_times(w, x))
    return total
```
