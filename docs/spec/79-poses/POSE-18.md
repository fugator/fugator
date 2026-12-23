---
type: rule
id: POSE-18
title: "Ob `project` trifft"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-18 Ob `project` trifft

> Ist d·n nicht 0, liegt die Tiefe s von q ([[CAM-07]]) von `near` bis `far` und ist e.scale nicht 0, ist das Ergebnis `(Some h)`, sonst `(None)`.

Satz N16 ([[ADR-0105]], F5, P7, P9). `near` und `far` gehören dazu, wie bei [[DRAW-41]]. Eine Ebene hinter dem Auge, eine hinter `far` und eine Pose der Größe 0 treffen nicht:

```pycon
>>> [first_value(f'(project (vec2 0.5 0.25) {e})') for e in ('(pose :pos (vec3 0.0 0.0 10.0))', '(pose :pos (vec3 0.0 0.0 -2000.0))', '(pose :scale 0.0)')]
['(None)', '(None)', '(None)']
```

Eine Ebene, in der das Auge liegt, trifft der Strahl am Auge, in der Tiefe 0, vor `near`; liegt auch der Strahl in ihr, ist d·n 0. `(Quat :w 0.70710677 :x 0.5 :y 0.5 :z 0.0)` dreht die Ebene so, dass n = (0.70710677, −0.70710677, 0) genau quer zur Blickrichtung steht: Bei (0, 0) läuft der Strahl in ihr, bei (0.5, 0.25) trifft er sie am Auge:

```pycon
>>> quer = '(pose :rot (Quat :w 0.70710677 :x 0.5 :y 0.5 :z 0.0))'
>>> first_value(f'(project (vec2 0.0 0.0) {quer})'), first_value(f'(project (vec2 0.5 0.25) {quer})')
('(None)', '(None)')
```

Ebenso die Ebene, die die Vierteldrehung um x aufstellt: Bei (0.5, 0.25) trifft der Strahl sie nahe am Auge, vor `near`:

```pycon
>>> first_value('(project (vec2 0.5 0.25) (pose :rot (Quat :w 0.70710677 :x 0.70710677 :y 0.0 :z 0.0)))')
'(None)'
```

Was `(None)` heißt, sagt das Programm; SZ-17 lässt den Punkt dann weg:

```fuga clean value=0.0
(match (project (vec2 0.5 0.25) (pose :scale 0.0)) ((Some h) h.scale) (_ 0.0))
```

## Modell

```python
def found_on(view, d, e):
    """(Some h) where the ray meets the plane of e from near to far and e has a size, else (None)."""
    n = plane_normal(e)
    if v_dot(d, n) == 0.0:
        return Case('None', ())
    q = hit_point(view, d, e, n)
    s = depth_of(view, q)
    if not view.near <= s <= view.far or pose_of(e)[2] == 0.0:
        return Case('None', ())
    return Case('Some', (Record('Hit', (('pos', hit_pos(e, q)), ('scale', hit_scale(view, s)))),))
```
