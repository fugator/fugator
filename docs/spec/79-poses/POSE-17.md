---
type: rule
id: POSE-17
title: "Der Treffpunkt"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-17 Der Treffpunkt

> Der Treffpunkt ist q = eye + λ·d mit n = R(e.rot, (0, 0, 1)) und λ = ((e.pos − eye)·n) / (d·n), wobei `·` zweier Vektoren rechnet wie `dot` ([[LIB-36]]) und jeder andere Schritt je Komponente einzeln gerundet ist.

Satz N15a ([[ADR-0105]], F5, P6). n ist die Richtung, die von der Ebene des Bilds absteht, R die Drehung aus [[POSE-10]]. Die Folge der Schritte zählt: Auf dem Boden, `(pose :pos (vec3 0.0 -1.0 0.0) :rot (Quat :w 0.70710677 :x -0.70710677 :y 0.0 :z 0.0))`, ist bei `p` = (0, −0.5) n = (0.0, 0.99999994, 0.00000006), d = (0, −0.0625, −1), λ = 15.999992 und q = (0.0, −0.99999952, −7.9999924), und `h.pos` ist (0.0, 7.9999924). Rechnete man den Treffpunkt im Raum von `(invert e)`, kämen andere Bits heraus, (0.0, 7.9999919). Die Zahlen sind nicht rund, weil 0.70710677 die Wurzel aus 1/2 nur in binary32 ist:

```pycon
>>> boden = '(pose :pos (vec3 0.0 -1.0 0.0) :rot (Quat :w 0.70710677 :x -0.70710677 :y 0.0 :z 0.0))'
>>> first_value(f'(project (vec2 0.0 -0.5) {boden})'), first_value(f'(project (vec2 0.5 -0.5) {boden})')
('(Some (Hit :pos (0.0 7.999992370605469) :scale 1.9999990463256836))', '(Some (Hit :pos (0.9999995231628418 7.999992370605469) :scale 1.9999990463256836))')
```

Von hinten gesehen, mit 180° um y, liegt der Punkt gespiegelt, wie es sein muss, wenn man auf die Rückseite eines Bilds malt:

```pycon
>>> first_value('(project (vec2 0.5 0.25) (pose :rot (Quat :w 0.0 :x 0.0 :y 1.0 :z 0.0)))')
'(Some (Hit :pos (-0.5 0.25) :scale 1.0))'
```

## Modell

```python
def plane_normal(e):
    return rotated(pose_of(e)[1], (0.0, 0.0, 1.0))


def hit_point(view, d, e, n):
    lam = f_div(v_dot(v_sub(pose_of(e)[0], view.eye), n), v_dot(d, n))
    return v_add(view.eye, v_mul(d, lam))
```
