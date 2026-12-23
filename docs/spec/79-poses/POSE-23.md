---
type: rule
id: POSE-23
title: "Wo `:pose` rechnet"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-23 Wo `:pose` rechnet

> `:pose (fn [s] …)` rechnet je Instanz auf der CPU.

Satz N21a unter Karte K1 A ([[ADR-0105]], P19), neben [[DRAW-59]]. Auf der CPU darf der Slot eine Liste lesen, eine Animation ([[ANIM-24]]) und ein `Stored`; so rechnet SZ-17 die Pose jedes Strichs aus den Animationen seiner Gruppen. Hier liest er eine Liste und legt den Strich doppelt so weit weg: halb so lang und halb so breit zu sehen.

```pycon
>>> SLOTS['draw-strokes'][':pose']
'cpu'
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (let [a (vec2 -0.5 0.0) b (vec2 0.5 0.0) tiefen [-4.0 -4.0]]
...   (draw-strokes [(Spur :curve (curve [a a b b]) :width 0.25 :color (rgb 1.0 1.0 1.0))]
...     :pose (fn [s] (pose :pos (vec3 0.0 0.0 (fold 0.0 tiefen (fn [x y] (+ x y))))))))''', 8, 8)
'8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0625;0.25;0.25;0.0625;0.0;0.0|0.0;0.0;0.0625;0.25;0.25;0.0625;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
```

## Modell

```python
SLOTS['draw-strokes'][':pose'] = 'cpu'
```
