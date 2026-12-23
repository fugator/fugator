---
type: rule
id: RASTER-49
title: "sample mit Filter"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# RASTER-49 sample mit Filter

> `sample` mit Filter mischt in einer Textur die vier nächsten Texelmitten bilinear, in einem Volumen die acht nächsten trilinear, erst in `x`, dann in `y`, dann in `z`: Je Richtung mit n Texeln ist t = u · n − 0.5, i = ⌊t⌋ und f = t − i, und gemischt werden die Texel i und i + 1 als `a · (1 − f) + b · f`, alles in binary32.

Satz N12 zu P3 ([[ADR-0058]]). `(sample r (vec2 0.375 0.5))` mit `r` = `[0.0 1.0]` bei 2 × 1 ergibt 0.25: t = 0.25, i = 0, f = 0.25. Bei `x` 0.1 ist t = −0.3, i = −1, und mit `:clamp` ergibt es 0.0:

```fuga clean value=gpu[0.25] size=2x1
(let [r (generate (rel 1.0) (fn [p] (- (* 2.0 p.uv.x) 0.5)))]
  (sample r (vec2 0.375 0.5)))
```

```fuga clean value=gpu[0.0] size=2x1
(let [r (generate (rel 1.0) (fn [p] (- (* 2.0 p.uv.x) 0.5)))]
  (sample r (vec2 0.1 0.5)))
```

Mit `:wrap` ist der Nachbar links der Texel rechts. In binary32 ist 0.1 · 2 − 0.5 die Zahl −0.30000001192…, also f = 0.69999998807…, und es mischt 1.0 mit 0.30000001192… und 0.0 mit f:

```fuga clean value=gpu[0.30000001192092896] size=2x1
(let [r (generate (rel 1.0) (fn [p] (- (* 2.0 p.uv.x) 0.5)))]
  (sample r (vec2 0.1 0.5) :edge :wrap))
```

In einer Textur mischt es erst in `x`, dann in `y`. In der Mitte von `a` liegen die vier Texel gleich weit: (1.0 + 2.0) / 2 und (3.0 + 4.0) / 2 ergeben 1.5 und 3.5, dazwischen 2.5. Ein Viertel weiter rechts unten sind es 3.25:

```fuga clean value=gpu[2.5] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (sample a (vec2 0.5 0.5)))
```

```fuga clean value=gpu[3.25] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (sample a (vec2 0.625 0.625)))
```

In einem Volumen sind es die acht nächsten; in der Mitte des Würfels mit `x + 2y + 4z` ist es 3.5:

```fuga clean value=gpu[3.5]
(let [w (generate (vox 2 2 2) (fn [p] (+ p.uvw.x (+ (* 2.0 p.uvw.y) (* 4.0 p.uvw.z)))))]
  (sample w (vec3 0.5 0.5 0.5)))
```

Eine Lage, die nicht so viele Richtungen hat wie das Raster, und eine Lage aus `Int` nehmen die Typen nicht an:

```fuga clean open=raster-signatures size=2x1
(let [r (generate (rel 1.0) (fn [p] 1.0))]
  (sample r (vec3 0.5 0.5 0.5)))
```

```fuga clean open=raster-signatures size=2x1
(let [r (generate (rel 1.0) (fn [p] 1.0))]
  (generate (rel 1.0) (fn [p] (sample r p.px))))
```

Über einem Raster von `Int` mischt `sample` nicht, auch wenn es nur einen Texel hat:

```fuga clean open=raster-signatures size=1x1
(let [g (fn [p] 1)]
  (sample (generate (rel 1.0) g) (vec2 0.5 0.5)))
```

## Modell

```python
@form('sample')
def eval_sample(node, env, run):
    (r, at), options = [evaluate(a, env, run) for a in call_parts(node)[0]], call_parts(node)[1]
    if not (isinstance(r, Raster) and isinstance(at, Vector) and len(at.components) == len(r.size)
            and all(isinstance(u, float) for u in at.components)):
        not_modelled('raster-signatures', f'sample in Zeile {node.line} an {show_value(at)}')
    edge = edge_of(options, node)
    if ':filter' in options:
        if text_of(options[':filter']) != ':nearest':
            not_modelled('raster-signatures', f'der Filter {text_of(options[":filter"])} in Zeile {node.line}')
        return Raster((), (texel_at(r, nearest_place(at.components, r.size), edge, run),))
    if not isinstance(r.texels[0], float):
        not_modelled('raster-signatures', f'sample mit Filter in Zeile {node.line} über {show_value(r.texels[0])}')
    return Raster((), (sampled(r, at.components, edge),))


def sampled(r, uv, edge):
    """Per direction t = u · n − 0.5, i = ⌊t⌋, f = t − i; the texels i and i + 1 mixed, first in x, then y, then z."""
    corners = []
    for u, n in zip(uv, r.size):
        t = float_result(float_result(u * n, 'sample') - 0.5, 'sample')
        corners.append((math.floor(t), float_result(t - math.floor(t), 'sample')))
    values = {k: texel_at(r, tuple(i + o for (i, f), o in zip(corners, k)), edge) for k in itertools.product((0, 1), repeat=len(uv))}
    for axis, (i, f) in enumerate(corners):
        values = {k: lerp(v, values[k[:axis] + (1,) + k[axis + 1:]], f) for k, v in values.items() if k[axis] == 0}
    return values[(0,) * len(uv)]


def lerp(a, b, f):
    """a · (1 − f) + b · f, each step in binary32."""
    return float_result(float_result(a * float_result(1.0 - f, 'sample'), 'sample') + float_result(b * f, 'sample'), 'sample')
```
