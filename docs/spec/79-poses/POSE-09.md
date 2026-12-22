---
type: rule
id: POSE-09
title: "`place` mit einer `Vec2`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-09 `place` mit einer `Vec2`

> Ist `v` eine `Vec2` (x, y), nimmt `place` den Punkt (x, y, 0).

Satz N8 ([[ADR-0105]], F2). Ein Punkt eines Bilds liegt in dessen Ebene z = 0, wie eine Lage `Vec2` beim Zeichnen ([[CAM-02]]). Mit `dreh` = `(Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0)`, 180° um z:

```pycon
>>> mit = '(let [dreh (Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0)] (place (pose :rot dreh) {}))'
>>> first_value(mit.format('(vec3 1.0 2.0 0.0)')), first_value(mit.format('(vec2 1.0 2.0)'))
('(-1.0 -2.0 0.0)', '(-1.0 -2.0 0.0)')
```

Das Ergebnis ist ein `Vec3`:

```fuga clean value=4.0
(let [p (place (pose :pos (vec3 0.0 0.0 4.0)) (vec2 1.0 2.0))] p.z)
```

## Modell

```python
def in_space(v):
    """A Vec2 (x, y) as the point (x, y, 0), a Vec3 as it is."""
    c = v.components
    return c + (0.0,) if len(c) == 2 else c
```
