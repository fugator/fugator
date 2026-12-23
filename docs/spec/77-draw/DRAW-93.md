---
type: rule
id: DRAW-93
title: "Ein Wert, der nicht in ein Raster aus :into passt"
status: decided
decisions:
  - "[[ADR-0104]]"
diagnostic: E-ZEICHNEN-08
---
# DRAW-93 Ein Wert, der nicht in ein Raster aus `:into` passt

> Ist das Ziel aus `:into` kein Record, ist ein Wert von `:fragment`, der nicht den Typ seiner Texel hat, `E-ZEICHNEN-08`.

Satz S10 aus F3 ([[ADR-0104]], ohne Karte; beantwortet [[NR-03]]). Eine `Color` in ein Raster aus `Float`:

```fuga finding=E-ZEICHNEN-08@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into (generate (rel 1.0) (fn [p] 0.5)) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Ein Record in ein Raster aus `Color`; das Ziel ist kein Record:

```fuga finding=E-ZEICHNEN-08@2 size=2x2
(defrecord Lage (color Color) (wet Float))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0))) :fragment (fn [f i] (Lage :color (rgb 1.0 1.0 1.0) :wet 0.5)))
```

Ein `Int` in ein Raster aus `Float`:

```fuga finding=E-ZEICHNEN-08@2 size=2x2
(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] 0.5))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into z :blend :replace :fragment (fn [f i] 1)))
```

Hat der Wert den Typ der Texel, mischt er hinein; Weiß über Blau, wie [[DRAW-22]] es zeigt, und eine `Float` in ein Raster aus `generate`:

```pycon
>>> picture('''(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 0.0 0.0 1.0)))]
...   (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))''', 2, 2, None)
'2x2[(1.0 1.0 1.0 1.0);(0.375 0.375 0.609375 0.609375)|(0.375 0.375 0.609375 0.609375);(0.0 0.0 0.0 0.0)]'
```

```fuga clean value=2x2[1.0;0.6875|0.6875;0.5] size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into (generate (rel 1.0) (fn [p] 0.5)) :fragment (fn [f i] 1.0))
```

## Modell

```python
@rule('DRAW-93')
def into_raster(facts):
    t = typing(facts)
    for node, value in drawn_values(facts):
        z = call_parts(node)[1].get(':into')
        target, whole = None if z is None else target_shown(z, facts, t), seen(value, t)
        if target is not None and not isinstance(target, dict) and not same_type(whole, target):
            yield Finding('E-ZEICHNEN-08', node.line, f'das Ziel aus :into ist ein Raster aus {show_type(target)}; der Wert von :fragment ist {show_type(whole)}')
```
