---
type: rule
id: POSE-11
title: "`compose`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-11 `compose`

> `(compose a b)` ist die Pose mit `pos` = `(place a b.pos)`, `rot` = a.rot ⊗ b.rot und `scale` = a.scale·b.scale: erst wie `b`, dann wie `a`.

Satz N10 ([[ADR-0105]], F1, F2). So liegt ein Bild in der Welt, wenn `a` die Pose seiner Gruppe ist und `b` seine eigene in ihr: Sitzt die Gruppe bei (0, 0, −2) und ihr Bild mit der Größe 0.5 bei (1, 0, 0) in ihr, liegt der Punkt (2, 0, 0) des Bilds bei (2, 0, −2), auf beiden Wegen:

```pycon
>>> gruppe = '(let [a (pose :pos (vec3 0.0 0.0 -2.0)) b (pose :pos (vec3 1.0 0.0 0.0) :scale 0.5)] {})'
>>> first_value(gruppe.format('(compose a b)'))
'(Pose :pos (1.0 0.0 -2.0) :rot (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0) :scale 0.5)'
>>> first_value(gruppe.format('(place (compose a b) (vec3 2.0 0.0 0.0))')), first_value(gruppe.format('(place a (place b (vec3 2.0 0.0 0.0)))'))
('(2.0 0.0 -2.0)', '(2.0 0.0 -2.0)')
```

Die Folge zählt: Erst um (1, 0, 0) schieben, dann um z drehen, ist ein anderer Ort als erst drehen, dann schieben:

```pycon
>>> zwei = '(let [dreh (pose :rot (Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0)) schieb (pose :pos (vec3 1.0 0.0 0.0))] {})'
>>> first_value(zwei.format('(let [e (compose dreh schieb)] e.pos)')), first_value(zwei.format('(let [e (compose schieb dreh)] e.pos)'))
('(-1.0 0.0 0.0)', '(1.0 0.0 0.0)')
```

```fuga finding=E-TYP-09@1
(compose (pose) (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0))
```

## Modell

```python
fixed_call('compose', (POSE, POSE), POSE)


@form('compose')
def eval_compose(node, env, run):
    return composed(*library_values('compose', node, env, run))


def composed(a, b):
    pos, rot, scale = pose_of(b)
    return pose_value(at_pose(a, pos), quat_product(pose_of(a)[1], rot), f_mul(pose_of(a)[2], scale))
```
