---
type: rule
id: DRAW-54
title: "draw-strokes"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-54 `draw-strokes`

> `draw-strokes` zeichnet je Element einer Sammlung einen Strich entlang seiner Kurve, mit `:size`, `:into`, `:blend`, `:order`, `:camera` und `:depth` wie `draw`.

Satz N37, aus N28 von [[ADR-0092]] ([[ADR-0094]]). Die Sammlung ist eine Liste, ein Pool oder eine `Seq`; jedes Element zeichnet einen Strich, in der Reihenfolge der Sammlung oder nach `:order` ([[DRAW-27]]), und der spätere liegt oben ([[DRAW-42]]). Das Beispiel der Karte K9, „A: Der spätere liegt oben“: zuerst ein roter Strich waagrecht, dann ein blauer senkrecht, beide mit der Breite 1.0 auf 8 × 8. Wo sie sich kreuzen, in den Zeilen und Spalten 2 bis 5, ist kein Rot:

```pycon
>>> kreuz = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (let [a (vec2 -1.0 0.0) b (vec2 1.0 0.0) c (vec2 0.0 1.0) d (vec2 0.0 -1.0)]
...   (draw-strokes [(Spur :curve (curve [a a b b]) :width 1.0 :color (rgb 1.0 0.0 0.0))
...                  (Spur :curve (curve [c c d d]) :width 1.0 :color (rgb 0.0 0.0 1.0))]))'''
>>> picture(kreuz, 8, 8, 'r'), picture(kreuz, 8, 8, 'b')
('8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|1.0;1.0;0.0;0.0;0.0;0.0;1.0;1.0|1.0;1.0;0.0;0.0;0.0;0.0;1.0;1.0|1.0;1.0;0.0;0.0;0.0;0.0;1.0;1.0|1.0;1.0;0.0;0.0;0.0;0.0;1.0;1.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]', '8x8[0.0;0.0;1.0;1.0;1.0;1.0;0.0;0.0|0.0;0.0;1.0;1.0;1.0;1.0;0.0;0.0|0.0;0.0;1.0;1.0;1.0;1.0;0.0;0.0|0.0;0.0;1.0;1.0;1.0;1.0;0.0;0.0|0.0;0.0;1.0;1.0;1.0;1.0;0.0;0.0|0.0;0.0;1.0;1.0;1.0;1.0;0.0;0.0|0.0;0.0;1.0;1.0;1.0;1.0;0.0;0.0|0.0;0.0;1.0;1.0;1.0;1.0;0.0;0.0]')
```

`:size`, `:into` und `:depth` wie bei `draw`: Mit `:depth true` gibt es einen Record mit `depth` und `color` ([[DRAW-48]]), und ohne Bezugsgröße ist es `E-GROESSE-02` ([[DRAW-22]]):

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (let [p (vec2 0.0 0.0)] (draw-strokes [(Spur :curve (curve [p p p p]) :width 1.0 :color (rgb 1.0 1.0 1.0))] :depth true))''', 2, 2)
'(:depth 2x2[7.528486251831055;7.528486251831055|7.528486251831055;7.528486251831055] :color 2x2[(0.1875 0.1875 0.1875 0.1875);(0.1875 0.1875 0.1875 0.1875)|(0.1875 0.1875 0.1875 0.1875);(0.1875 0.1875 0.1875 0.1875)])'
```

```fuga finding=E-GROESSE-02@2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes (list Spur))
```

Die Sammlung ist eine Sammlung, und weitere Argumente ohne Namen hat `draw-strokes` nicht:

```fuga finding=E-TYP-07@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes (Spur :curve (curve (list Vec2)) :width 1.0 :color (rgb 1.0 1.0 1.0)))
```

```fuga finding=E-AUFRUF-01@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes (list Spur) (list Spur))
```

`:camera` nimmt wie bei `draw` eine Kamera ([[CAM-03]], [[CAM-08]]), und das Ergebnis ist wie dort ein Raster, als Bedingung eines `if` auf der Ebene seiner Form ([[GPU-30]]):

```fuga finding=E-TYP-09@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes [(Spur :curve (curve [(vec2 -1.0 0.0) (vec2 -1.0 0.0) (vec2 1.0 0.0) (vec2 1.0 0.0)]) :width 1.0 :color (rgb 1.0 1.0 1.0))] :camera 1.0)
```

```fuga finding=E-LIFT-01@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(if (draw-strokes [(Spur :curve (curve [(vec2 -1.0 0.0) (vec2 -1.0 0.0) (vec2 1.0 0.0) (vec2 1.0 0.0)]) :width 1.0 :color (rgb 1.0 1.0 1.0))]) 1 2)
```

## Modell

```python
@typer('draw-strokes')
def type_strokes(node, t):
    parts = named_call('draw-strokes', node, t, 1, (), STROKE_OPTIONS)
    if parts is None:
        return RASTER
    (xs,), options = parts
    typed = {word: type_of(value, t) for word, value in options.items()}
    element, vertex, value = element_type(type_of(xs, t), node, t), t.var(node.line), t.var(node.line)
    type_options(typed, element, node, t)
    type_stroke_fields(typed, element, vertex, node, t)
    type_stroke_slots(typed, element, value, node, t)
    for reads in STROKE_READS:
        reads(typed, element, node, t)
    t.facts.note('strokes', (node, element, vertex))
    t.facts.note('stroked', (node, value))
    return RASTER


@form('draw-strokes')
def eval_strokes(node, env, run):
    xs = evaluate(call_parts(node)[0][0], env, run)
    options = draw_options(node, env, run)
    canvas = target_of(options, node, run)
    view = view_for(options.get(':camera'), node)
    if view is not None:
        for group in by_id(instances_in_order(elements(xs, node), options, run, node), options, run, node):
            paint(canvas, view, [stroke_part(s, view, canvas, options, run, node) for s in group])
    return finished(canvas)


GPU_FORMS['draw-strokes'] = flat
ON_GPU.add('draw-strokes')
```
