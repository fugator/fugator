---
type: rule
id: POSE-22
title: "`draw-strokes` liest `pose`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-22 `draw-strokes` liest `pose`

> `draw-strokes` liest von einem Element auch `pose`, eine `Pose`, wenn es das gibt.

Satz N21 unter Karte K1 A ([[ADR-0105]]: „A: draw-strokes liest pose“, 22.12.2026, 13:36:12 UTC). Neben `curve`, `width`, `color` und `id` ([[DRAW-56]]) liest `draw-strokes` das Feld `pose`, und ein Slot `:pose` ersetzt es, wie jeder Slot das Feld seines Namens ([[DRAW-55]]); wo er rechnet, sagt [[POSE-23]], was die Pose tut, [[POSE-24]]. Ein Strich bei y = 0 mit der Breite 0.5 deckt auf 8 × 8 die Zeilen 3 und 4; liegt sein Bild bei (0, 0.5, 0), deckt er die Zeilen 1 und 2:

```pycon
>>> bild = '''(defrecord Bild (curve (Curve Vec2)) (width Float) (color Color) (pose Pose))
... (let [a (vec2 -4.0 0.0) b (vec2 4.0 0.0)]
...   (draw-strokes [(Bild :curve (curve [a a b b]) :width 0.5 :color (rgb 1.0 1.0 1.0) :pose (pose :pos (vec3 0.0 {} 0.0)))]))'''
>>> picture(bild.format('0.0'), 8, 8)
'8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
>>> picture(bild.format('0.5'), 8, 8)
'8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
```

Ein Element ohne Feld `pose` zeichnet wie bisher ([[DRAW-53]]). Ein Feld `pose` anderer Art ist `E-TYP-09` (P18), wie ein Feld `width` aus `Int`:

```fuga finding=E-TYP-09@2 size=2x2
(defrecord S (curve (Curve Vec2)) (width Float) (color Color) (pose Float))
(draw-strokes (list S))
```

```fuga finding=E-TYP-09@2 size=2x2
(defrecord S (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes (list S) :pose (fn [s] 1.0))
```

```fuga clean size=2x2
(defrecord S (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes (list S) :pose (fn [s] (pose :scale 2.0)))
```

## Modell

Der Prüfer nimmt den Typ aus dem Slot, sonst, sobald er den Typ des Elements kennt, aus dessen Feld `pose`, wie [[DRAW-56]] es für die übrigen Felder tut.

```python
STROKE_OPTIONS.append(':pose')      # the slot of the field pose (DRAW-55)


def type_stroke_pose(typed, element, node, t):
    if ':pose' in typed:
        t.expect(fn_type([element], POSE), typed[':pose'], node.line, ':pose von draw-strokes')
        return

    def check():
        whole = seen(element, t)
        fields = t.facts.notes['fields'].get(whole.name, {}) if is_record(whole, t) else {}
        if 'pose' in fields:
            t.expect(POSE, fields['pose'], node.line, 'das Feld pose des Elements von draw-strokes')
    t.known(element, check)


STROKE_READS.append(type_stroke_pose)
```
