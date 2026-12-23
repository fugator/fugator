---
type: rule
id: DRAW-46
title: ":camera"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`view_for` in [[CAM-08]]."
---
# DRAW-46 `:camera`

> Mit `:camera c` zeichnet `draw` mit der Kamera `c`.

Satz N33 ([[ADR-0094]]). Wie sie abbildet, sagt [[CAM-06]]. Hier steht sie fast wie die von [[CAM-08]] und dann doppelt so weit weg:

```pycon
>>> mit = '''(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0))
...   :camera (camera :eye (vec3 0.0 0.0 {z}) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 14.25))'''
>>> picture(mit.format(z=8.0), 2, 2)
'2x2[1.0;0.375|0.375;0.0]'
>>> picture(mit.format(z=16.0), 2, 2)
'2x2[0.25;0.0625|0.0625;0.0]'
```

Eine Kamera, die nicht zeichnen kann, gibt das leere Ziel ([[CAM-09]]):

```pycon
>>> picture('''(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0))
...   :camera (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 8.0) :up (vec3 0.0 1.0 0.0) :fov 14.25))''', 2, 2)
'2x2[0.0;0.0|0.0;0.0]'
```

`:camera` ist eine Kamera:

```fuga finding=E-TYP-09@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)) :camera 8.0)
```
