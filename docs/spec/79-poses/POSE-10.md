---
type: rule
id: POSE-10
title: "Die Drehung eines Punkts"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-10 Die Drehung eines Punkts

> Die Drehung R(q, m) eines `Vec3` m ist m + q.w·t + u × t, mit u = (q.x, q.y, q.z) und t = 2·(u × m), jeder Schritt je Komponente einzeln gerundet.

Satz N9 ([[ADR-0105]], F2, P6). Das Kreuzprodukt rechnet wie [[POSE-01]], und die Summe von links. Für `dreh` = (0, 0, 0, 1) und m = (1, 2, 0): t = 2·(u × m) = (−4, 2, 0), m + q.w·t = (1, 2, 0), u × t = (−2, −4, 0), zusammen (−1, −2, 0) ([[POSE-09]]). 180° um x legt y nach −y und z nach −z:

```pycon
>>> um_x = '(place (pose :rot (Quat :w 0.0 :x 1.0 :y 0.0 :z 0.0)) {})'
>>> [first_value(um_x.format(v)) for v in ('(vec3 1.0 0.0 0.0)', '(vec3 0.0 1.0 0.0)', '(vec3 0.0 0.0 1.0)')]
['(1.0 0.0 0.0)', '(0.0 -1.0 0.0)', '(0.0 0.0 -1.0)']
```

Eine `Quat`, deren Länge nicht 1 ist, gibt keine Drehung, und `place` rechnet sie ohne Warnung nach demselben Satz (P8): (2, 0, 0, 0) lässt jeden Punkt, wo er ist, (0, 0, 0, 2) legt (1, 0, 0) nach (−7, 0, 0) und (0, 1, 0) nach (0, −7, 0) und lässt (0, 0, 1), wo es ist:

```pycon
>>> lang = '(place (pose :rot (Quat :w {} :x 0.0 :y 0.0 :z {})) {})'
>>> first_value(lang.format('2.0', '0.0', '(vec3 1.0 2.0 3.0)'))
'(1.0 2.0 3.0)'
>>> [first_value(lang.format('0.0', '2.0', v)) for v in ('(vec3 1.0 0.0 0.0)', '(vec3 0.0 1.0 0.0)', '(vec3 0.0 0.0 1.0)')]
['(-7.0 0.0 0.0)', '(0.0 -7.0 0.0)', '(0.0 0.0 1.0)']
```

## Modell

```python
def rotated(q, m):
    """R(q, m) for q as (w, x, y, z) and m as three numbers."""
    w, u = q[0], q[1:]
    t = v_mul(v_cross(u, m), 2.0)
    return v_add(v_add(m, v_mul(t, w)), v_cross(u, t))
```
