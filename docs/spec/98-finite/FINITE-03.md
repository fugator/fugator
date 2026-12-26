---
type: rule
id: FINITE-03
title: "`finite`"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-03 `finite`

> `(finite x ersatz)` ist `x`, wenn jede Zahl in `x` endlich ist, und sonst `ersatz`.

Satz N22 zu P2 ([[ADR-0162]]), aus `ne-abschluss.md` 6.5 Punkt 1. `x` ist hier 1.0, NaN, 3.0:

```fuga clean value=1.0,0.0,3.0
(let [t (+ (prev t 0) 1)
      x (if (= t 2) (/ 0.0 0.0) (float t))]
  (finite x 0))
```

```fuga clean value=[5.0|6.0]
(let [v (finite (vec2 (/ 0.0 0.0) 1.0) (vec2 5.0 6.0))] [v.x v.y])
```

Über einem Bild je Texel, und in einem Körper auf der GPU ebenso:

```fuga clean value=2x1[0.0;3.0] size=2x1
(let [r (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (/ 0.0 0.0) 3.0)))]
  (finite r 0.0))
```

```fuga clean value=2x1[9.0;2.0] size=2x1
(generate (rel 1.0) (fn [p] (finite (/ 1.0 (- p.uv.x 0.25)) 9.0)))
```

Eines sieht `finite` im Körper eines `generate` nicht: dass ein Wert erst beim Speichern in 16 Bit überläuft ([[FINITE-08]]), denn gerechnet wird dort mit 32 Bit. Dagegen steht es außen, um das fertige Bild:

```pycon
>>> innen = '(generate (rel 1.0) (fn [p] (finite (rgb 70000.0 0.0 0.0) (rgb 1.0 0.0 0.0))))'
>>> aussen = '(let [neu (generate (rel 1.0) (fn [p] (rgb 70000.0 0.0 0.0)))] (finite neu (rgb 1.0 0.0 0.0)))'
>>> [picture(text, 1, 1, 'r') for text in (innen, aussen)]
['1x1[inf]', '1x1[1.0]']
```

## Modell

```python
@form('finite')
def eval_finite_or(node, env, run):
    x, other = library_values(node, env, run)
    return x if is_finite(x) else other
```
