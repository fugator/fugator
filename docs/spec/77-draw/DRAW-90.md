---
type: rule
id: DRAW-90
title: "draw-strokes nur auf oberster Ebene"
status: decided
decisions:
  - "[[ADR-0104]]"
diagnostic: E-ZEICHNEN-04
---
# DRAW-90 `draw-strokes` nur auf oberster Ebene

> `draw-strokes` steht nur auf oberster Ebene; in einem GPU-Körper ist es `E-ZEICHNEN-04`.

Satz S7 aus F2 ([[ADR-0104]], ohne Karte; beantwortet [[NR-02]] mit Antwort 1). Wie `draw` ([[DRAW-45]]): Eine Röhre deckt man so wenig je Texel eines anderen Rasters wie ein Dreieck. Im Delegate von `generate`, auch über einen Operator, den er aufruft; dort am Aufruf ([[GPU-23]]). Die Liste ist dort zudem `E-GPU-04` ([[GPU-29]]):

```fuga finding=E-GPU-04@3,E-ZEICHNEN-04@3 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defop bild [(x Float)] -> Float (let [b (draw-strokes (list Spur))] x))
(generate (rel 1.0) (fn [p] (bild p.uv.x)))
```

Auf oberster Ebene aufgerufen geht derselbe Operator:

```fuga clean value=0.5 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defop bild [(x Float)] -> Float (let [b (draw-strokes (list Spur))] x))
(bild 0.5)
```

[[GPU-17]] steht nicht entgegen: Was keine Regel in einem GPU-Körper verbietet, darf dort stehen, und dieser Satz verbietet es.

## Modell

```python
@rule('DRAW-90')
def strokes_on_top(facts):
    bodies = gpu_bodies(facts)
    for node in calls_of(facts, lambda head: head == 'draw-strokes'):
        for line in reported(node, bodies):
            yield Finding('E-ZEICHNEN-04', line, 'draw-strokes steht nur auf oberster Ebene, nicht in einem GPU-Körper')
```
