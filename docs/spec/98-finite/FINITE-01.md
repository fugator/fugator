---
type: rule
id: FINITE-01
title: "`is-nan`"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-01 `is-nan`

> `(is-nan x)` ist wahr, wenn eine Zahl in `x` NaN ist.

Satz N20 zu P2 ([[ADR-0162]]), aus `ne-abschluss.md` 6.5 Punkt 1. Unendlich ist kein NaN:

```fuga clean value=[true|false|false]
[(is-nan (/ 0.0 0.0)) (is-nan (/ 1.0 0.0)) (is-nan 1.0)]
```

Einen Vektor und eine Farbe sieht es als Ganzes, wie die Zelle ([[FINITE-06]]):

```fuga clean value=[true|false|true]
(let [nan (/ 0.0 0.0)] [(is-nan (vec2 1.0 nan)) (is-nan (vec3 1.0 2.0 (/ 1.0 0.0))) (is-nan (rgb 0.5 nan 1.0))])
```

Über einem Bild fragt es je Texel ([[RASTER-31]]); so findet man kaputte Texel und malt sie an:

```pycon
>>> text = '''(let [x (generate (rel 1.0) (fn [p] (let [h (if (< p.uv.x 0.5) (/ 0.0 0.0) 3.0)] (rgb h h h))))]
...   {})'''
>>> [picture(text.format(was), 2, 1, 'r') for was in ('x', '(select (is-nan x) (rgb 1 1 1) x)')]
['2x1[NaN;3.0]', '2x1[1.0;3.0]']
```

## Modell

```python
@form('is-nan')
def eval_is_nan(node, env, run):
    (x,) = library_values(node, env, run)
    return any(is_nan(c) for c in components(x) or (x,))
```
