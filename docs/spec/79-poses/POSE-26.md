---
type: rule
id: POSE-26
title: "`project` mit einer Kamera, die nichts zeigt"
status: decided
decisions:
  - "[[ADR-0105]]"
implementation: "`(None)` gibt `met`, vor dem Strahl ([[POSE-16]]); die Warnung zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]])."
---
# POSE-26 `project` mit einer Kamera, die nichts zeigt

> Zeigt die Kamera `c` nach [[CAM-09]] nichts, gibt `project` `(None)` und eine Warnung zur Laufzeit.

Die Antwort von Johannes auf [[NR-110]] ([[ADR-0105]], „Abweichungen vom Dokument“), wie bei `draw`: `project` und `draw` verhalten sich an derselben Kamera gleich. Mit `eye` gleich `target`, `up` in der Blickrichtung oder von der Länge 0, einem `fov` von 0 oder 180, `near` 0 oder nicht vor `far` zeigt sie nichts; knapp daneben zeigt sie etwas, und das Modell hält an `tan` ([[CAM-06]], [[NR-77]]):

```pycon
>>> mit = '(project (vec2 0.5 0.25) (pose) :camera (camera :eye (vec3 {eye}) :target (vec3 0.0 0.0 0.0) :up (vec3 {up}) :fov {fov} :near {near}))'
>>> gut = dict(eye='0.0 0.0 8.0', up='0.0 1.0 0.0', fov='14.25', near='0.01')
>>> [first_value(mit.format(**dict(gut, **anders))) for anders in
...  [dict(eye='0.0 0.0 0.0'), dict(up='0.0 0.0 -2.0'), dict(up='0.0 0.0 0.0'), dict(fov='0.0'), dict(fov='180.0'), dict(near='0.0'), dict(near='2000.0')]]
['(None)', '(None)', '(None)', '(None)', '(None)', '(None)', '(None)']
>>> first_value(mit.format(**dict(gut, up='0.0 0.001 1.0')))
Traceback (most recent call last):
  ...
Unspecified: NR-77: tan für die Kamera in Zeile 1: k = 2 tan(fov/2)
```

Ein Programm, das malt, lässt den Punkt dann weg, wie einen, der die Ebene nicht trifft ([[POSE-18]]):

```fuga clean value=0.0
(match (project (vec2 0.5 0.25) (pose) :camera (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 0.0 -1.0) :fov 14.25))
  ((Some h) h.scale)
  (_ 0.0))
```

Der Punkt und die Pose werden auch dann gerechnet; an `turn` hält das Modell an ([[POSE-03]], [[NR-77]]):

```fuga clean open=NR-77
(project (vec2 0.5 0.25) (pose :rot (turn (vec3 0.0 1.0 0.0) 0.5)) :camera (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 8.0) :up (vec3 0.0 1.0 0.0) :fov 14.25))
```

## Modell

```python
def met(view, p, e):
    """What project gives: (None) where the camera shows nothing (CAM-09), else what the ray of the pen meets."""
    return Case('None', ()) if view is None else found_on(view, pen_ray(view, p), e)
```
