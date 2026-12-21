---
type: rule
id: CAM-01
title: "Die Welt"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "kein eigener Code: Die Lagen der Welt sind Punkte aus drei Zahlen, und die Kamera bildet sie ab ([[CAM-06]], [[CAM-08]]); dass die Welt rechtshändig ist, sagen die Richtungen r = f × `up` und o = r × f."
---
# CAM-01 Die Welt

> Die Welt des Zeichnens hat drei Achsen x, y und z mit gleicher Einheit und ist rechtshändig.

Satz N1 ([[ADR-0094]], F10). Unter der Kamera ohne Angabe ([[CAM-08]]) zeigt x nach rechts und y nach oben; rechtshändig zeigt z dann aus dem Bild heraus, zur Kamera hin. Ein Punkt bei z = 4 liegt halb so weit von der Kamera wie einer bei z = 0 und rückt doppelt so weit von der Mitte: Auf einem quadratischen Ziel liegt (0.5, 0, 0) bei drei Vierteln der Breite, (0.5, 0, 4) am rechten Rand.

```pycon
>>> project(CANVAS, (0.5, 0.0, 0.0), 1.0), project(CANVAS, (0.5, 0.0, 4.0), 1.0)
((0.75, 0.5, 8.0), (1.0, 0.5, 4.0))
```

Gleiche Einheit: Ein Punkt eines Strichs ist eine Kugel ([[DRAW-52]]) und erscheint rund, auch auf einem Ziel, das doppelt so breit wie hoch ist. Der Strich `(curve [p p p p])` mit p = (0, 0) und Breite 1.0 deckt auf 8 × 4 die vier mittleren Texel in jeder Richtung gleich:

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (let [p (vec2 0.0 0.0)]
...   (draw-strokes [(Spur :curve (curve [p p p p]) :width 1.0 :color (rgb 1.0 1.0 1.0))]))''', 8, 4)
'8x4[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.8125;0.8125;0.0;0.0;0.0|0.0;0.0;0.0;0.8125;0.8125;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
```
