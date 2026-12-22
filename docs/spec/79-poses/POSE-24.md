---
type: rule
id: POSE-24
title: "Der Strich in der Welt"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-24 Der Strich in der Welt

> Mit einer Pose e liegt jeder Punkt q der zerlegten Kurve, nachdem `:grow` geschnitten und `:offset` geschoben hat, in der Welt bei `(place e q)`.

Satz N22 unter Karte K1 A ([[ADR-0105]], F3). Für ein Element mit einer Pose ist (x, y, 0) von [[CAM-02]] darum ein Punkt der Ebene seines Bilds, und `p` von [[DRAW-61]] und die Normale von [[DRAW-62]] liegen in dieser Ebene; `:offset` zittert in ihr und dreht sich mit ihr (Z5). `.u` bleibt der Anteil an der Länge ([[DRAW-66]]), `.normal` ([[DRAW-67]]) ist eine Richtung der Welt, nach dem Legen (Z6). Das Beispiel der Karte K1: Ein waagrechter Strich von (−4, 0) nach (4, 0) mit Breite 0.5 und `:offset (fn [s p u] 0.25)` deckt ohne Pose die Zeilen 2 und 3. Steht sein Bild auf dem Kopf, 180° um x, rückt er in seiner Ebene nach oben und liegt in der Welt unten, in den Zeilen 4 und 5:

```pycon
>>> kopf = '''(defrecord Bild (curve (Curve Vec2)) (width Float) (color Color) (pose Pose))
... (let [a (vec2 -4.0 0.0) b (vec2 4.0 0.0)]
...   (draw-strokes [(Bild :curve (curve [a a b b]) :width 0.5 :color (rgb 1.0 1.0 1.0) :pose (pose :rot {}))]
...     :offset (fn [s p u] 0.25)))'''
>>> picture(kopf.format('(Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0)'), 8, 8)
'8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
>>> picture(kopf.format('(Quat :w 0.0 :x 1.0 :y 0.0 :z 0.0)'), 8, 8)
'8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
```

Die Breite bleibt in Einheiten der Welt (Karte K2 B, [[DRAW-14]], [[DRAW-70]]): Mit `(pose :scale 2.0)` wird ein Strich von (−0.5, 0) nach (0.5, 0) mit Breite 0.25 doppelt so lang, aber nicht dicker; die Zeilen 3 und 4 sind achtmal 0.5. Doppelt so weit weg, mit `(pose :pos (vec3 0.0 0.0 -8.0) :scale 2.0)`, sieht er so lang aus wie ohne Pose und halb so dick:

```pycon
>>> mond = '''(defrecord Bild (curve (Curve Vec2)) (width Float) (color Color) (pose Pose))
... (let [a (vec2 -0.5 0.0) b (vec2 0.5 0.0)]
...   (draw-strokes [(Bild :curve (curve [a a b b]) :width 0.25 :color (rgb 1.0 1.0 1.0) :pose {})]))'''
>>> picture(mond.format('(pose :scale 2.0)'), 8, 8)
'8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.5;0.5;0.5;0.5;0.5;0.5;0.5;0.5|0.5;0.5;0.5;0.5;0.5;0.5;0.5;0.5|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
>>> picture(mond.format('(pose :pos (vec3 0.0 0.0 -8.0) :scale 2.0)'), 8, 8)
'8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0625;0.25;0.25;0.25;0.25;0.0625;0.0|0.0;0.0625;0.25;0.25;0.25;0.25;0.0625;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
```

Mit der Größe 0 liegen alle Punkte auf `pos`, und der Strich ist ein runder Punkt seiner Breite, hier 0.5:

```pycon
>>> punkt = '''(defrecord Bild (curve (Curve Vec2)) (width Float) (color Color) (pose Pose))
... (let [a (vec2 -4.0 0.0) b (vec2 4.0 0.0)]
...   (draw-strokes [(Bild :curve (curve [a a b b]) :width 0.5 :color (rgb 1.0 1.0 1.0) :pose (pose :scale 0.0))]))'''
>>> picture(punkt, 8, 8)
'8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.8125;0.8125;0.0;0.0;0.0|0.0;0.0;0.0;0.8125;0.8125;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
```

Anders als die Breite wächst `:offset` mit der Größe, denn es schiebt vor dem Legen: Unter `(pose :scale 2.0)` schiebt `(fn [s p u] 0.25)` den Strich um 0.5 in der Welt, zwei Zeilen statt einer:

```pycon
>>> versatz = '''(defrecord Bild (curve (Curve Vec2)) (width Float) (color Color) (pose Pose))
... (let [a (vec2 -4.0 0.0) b (vec2 4.0 0.0)]
...   (draw-strokes [(Bild :curve (curve [a a b b]) :width 0.5 :color (rgb 1.0 1.0 1.0) :pose (pose :scale 2.0))]
...     :offset (fn [s p u] 0.25)))'''
>>> picture(versatz, 8, 8)
'8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
```

`:grow` schneidet in der Ebene des Bilds, vor dem Legen: Die erste Hälfte des Strichs von (−4, 0) nach (4, 0) liegt mit 180° um y rechts, und ihre runde Kappe bei x = 0 reicht ein Stück in die Spalte links der Mitte ([[DRAW-53]]):

```pycon
>>> halb = '''(defrecord Bild (curve (Curve Vec2)) (width Float) (color Color) (pose Pose))
... (let [a (vec2 -4.0 0.0) b (vec2 4.0 0.0)]
...   (draw-strokes [(Bild :curve (curve [a a b b]) :width 0.5 :color (rgb 1.0 1.0 1.0) :pose (pose :rot (Quat :w 0.0 :x 0.0 :y 1.0 :z 0.0)))]
...     :grow (fn [s] 0.5)))'''
>>> picture(halb, 8, 8)
'8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.8125;1.0;1.0;1.0;1.0|0.0;0.0;0.0;0.8125;1.0;1.0;1.0;1.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
```

## Modell

```python
def placed_stroke(points, s, options, run, node):
    """The points of the stroke placed with its pose, from the slot :pose or the field pose; as they are without."""
    e = stroke_field(s, 'pose', options, run, node)
    return points if e is None else [(at_pose(e, p), w, c, length) for p, w, c, length in points]


PLACING.append(placed_stroke)
```
