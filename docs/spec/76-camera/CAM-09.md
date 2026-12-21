---
type: rule
id: CAM-09
title: "Eine Kamera, die nichts zeigt"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "Das Ziel bleibt, wie es beginnt ([[DRAW-22]]); die Warnung zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]])."
---
# CAM-09 Eine Kamera, die nichts zeigt

> Ist `eye` gleich `target`, liegt `up` in der Blickrichtung, ist `fov` höchstens 0 oder mindestens 180, oder ist `near` höchstens 0 oder mindestens `far`, zeichnet `draw` nichts und gibt eine Warnung zur Laufzeit.

Satz N8 im Wortlaut des Nachtrags vom 19.12.2026, 13:41 UTC ([[ADR-0094]], P10). Die Kamera ist ein Wert, den der Prüfer nicht kennt; das Modell prüft sie vor `tan` ([[CAM-06]]) und zeichnet ein leeres Raster. `up` liegt in der Blickrichtung, auch wenn er nach hinten zeigt oder die Länge 0 hat; knapp daneben zeigt die Kamera etwas, und das Modell hält an `tan`:

```pycon
>>> mit = '''(let [m (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 -1.0 1.0)])]
...   (draw m :camera (camera :eye (vec3 {eye}) :target (vec3 0.0 0.0 0.0) :up (vec3 {up}) :fov {fov} :near {near})
...           :fragment (fn [f i] (rgb 1.0 1.0 1.0))))'''
>>> gut = dict(eye='0.0 0.0 8.0', up='0.0 1.0 0.0', fov='14.25', near='0.01')
>>> [picture(mit.format(**dict(gut, **anders)), 2, 2) for anders in
...  [dict(eye='0.0 0.0 0.0'), dict(up='0.0 0.0 -2.0'), dict(fov='0.0'), dict(fov='180.0'), dict(near='0.0'), dict(near='2000.0')]]
['2x2[0.0;0.0|0.0;0.0]', '2x2[0.0;0.0|0.0;0.0]', '2x2[0.0;0.0|0.0;0.0]', '2x2[0.0;0.0|0.0;0.0]', '2x2[0.0;0.0|0.0;0.0]', '2x2[0.0;0.0|0.0;0.0]']
>>> picture(mit.format(**dict(gut, up='0.0 0.0 0.0')), 2, 2)
'2x2[0.0;0.0|0.0;0.0]'
>>> picture(mit.format(**dict(gut, up='0.0 0.001 1.0')), 2, 2)
Traceback (most recent call last):
  ...
Unspecified: NR-77: tan für die Kamera in Zeile 2: k = 2 tan(fov/2)
```

## Modell

```python
def drawable(camera):
    c = dict(camera.fields)
    eye, target, up = (c[name].components for name in ('eye', 'target', 'up'))
    return not (eye == target or v_cross(v_sub(target, eye), up) == (0.0, 0.0, 0.0)
                or c['fov'] <= 0.0 or c['fov'] >= 180.0 or c['near'] <= 0.0 or c['near'] >= c['far'])
```
