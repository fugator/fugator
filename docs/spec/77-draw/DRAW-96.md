---
type: rule
id: DRAW-96
title: "Eine andere Art zu mischen im Lauf"
status: decided
decisions:
  - "[[ADR-0104]]"
---
# DRAW-96 Eine andere Art zu mischen im Lauf

> Ist das Keyword hinter `:blend` erst im Lauf ein anderes, scheitert der Aufruf in diesem Tick.

Satz S13 aus F5 ([[ADR-0104]], ohne Karte; beantwortet [[NR-05]]). Das Keyword darf im Lauf feststehen: Hier gibt es ein `fn`, und der Text hinter `:blend` zeigt es nicht ([[DRAW-95]]). Ein Ausdruck, der scheitert, hat in diesem Tick keinen Wert, wie bei [[RASTER-24]]; was dann aussetzt, sagt [[88-failure]]:

```fuga clean value=_ size=2x2
(let [art (fn [k] k)]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend (art :mix) :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

Der Aufruf scheitert, auch wo keine Form einen Probepunkt deckt, und ebenso an `draw-strokes`:

```fuga clean value=_ size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(let [art (fn [k] k)]
  (draw-strokes (list Spur) :blend (art :mix)))
```

Der Fehler heißt `"blend"` ([[FAIL-18]]):

```fuga clean value="blend" size=2x2
(let [art (fn [k] k)
      m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])]
  (match (catch (draw m :blend (art :mix) :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
    ((Ok v) "ok")
    ((Err f) f.text)))
```

Mit einer der vier Arten rechnet es:

```fuga clean value=2x2[1.0;0.375|0.375;0.0] size=2x2
(let [art (fn [k] k)]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend (art :add) :fragment (fn [f i] 1.0)))
```

## Modell

```python
def blend_of(options, node):
    """The way to mix: :over without :blend. Another keyword, which the checker did not see, fails the call in this
    tick."""
    blend = options[':blend'].text if ':blend' in options else ':over'
    if blend not in BLENDS:
        failed('blend')
    return blend
```
