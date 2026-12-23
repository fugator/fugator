---
type: rule
id: POSE-08
title: "`place`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-08 `place`

> `(place e v)` ist der Punkt e.pos + R(e.rot, e.scale·v): der Punkt `v` der Pose `e` in dem Raum, in dem `e` liegt.

Satz N7 ([[ADR-0105]], F2). Erst die Größe, dann die Drehung ([[POSE-10]]), zuletzt der Ort. Mit der Größe 2 und dem Ort (1, 2, 3) liegt (1, 0, 0) bei (3, 2, 3); mit `(pose)` liegt jeder Punkt, wo er ist:

```pycon
>>> first_value('(place (pose :pos (vec3 1.0 2.0 3.0) :scale 2.0) (vec3 1.0 0.0 0.0))')
'(3.0 2.0 3.0)'
>>> first_value('(place (pose) (vec3 0.5 -0.25 7.0))')
'(0.5 -0.25 7.0)'
```

Eine negative Größe spiegelt durch den Ort der Pose, eine Größe 0 legt jeden Punkt auf ihn (P7):

```pycon
>>> first_value('(place (pose :pos (vec3 1.0 0.0 0.0) :scale -1.0) (vec3 1.0 2.0 0.0))')
'(0.0 -2.0 0.0)'
>>> first_value('(place (pose :pos (vec3 1.0 0.0 0.0) :scale 0.0) (vec3 1.0 2.0 0.0))')
'(1.0 0.0 0.0)'
```

Die Pose steht vorn, der Punkt ist ein `Vec3` oder ein `Vec2` ([[POSE-09]]):

```fuga finding=E-TYP-09@1
(place (vec3 1.0 0.0 0.0) (pose))
```

```fuga finding=E-TYP-09@1
(place (vec3 1.0 0.0 0.0) (vec3 1.0 0.0 0.0))
```

```fuga finding=E-TYP-09@1
(place (pose) 1.0)
```

```fuga finding=E-AUFRUF-01@1
(place (pose) (vec3 1.0 0.0 0.0) 1.0)
```

Steht der Typ des Punkts erst später fest und kennt ihn nur die Bibliothek, sagt sie, was `place` ergibt:

```fuga clean open=library
(let [f (fn [v] (place (pose) v))] (f (smooth 1.0)))
```

```fuga clean value=3.0
(let [hin (fn [v] (place (pose :scale 2.0) v))
      p (hin (vec3 1.5 0.0 0.0))]
  p.x)
```

## Modell

```python
library_calls('place')
TAKES['place'] = (POSE, (VEC2, VEC3))
ALWAYS['place'] = VEC3


@typer('place')
def type_place(node, t):
    def typed(args):
        t.expect(POSE, args[0], argument(node, 0), 'place')
        return waiting_type(node, t, args[1:], lambda: point_type(args[1], node, t))
    return library_typed('place', node, t, 2, 2, typed)


def point_type(v, node, t):
    if any_of('place', [v], node, t):
        return ANY
    if seen(v, t) not in (VEC2, VEC3):
        return mismatched('place', seen(v, t), argument(node, 1), t)
    return VEC3


@form('place')
def eval_place(node, env, run):
    e, v = typed_values('place', node, env, run)
    return Vector(at_pose(e, in_space(v)))


def at_pose(e, v):
    """The point v, as three numbers, of the pose e in the space in which e lies."""
    pos, rot, scale = pose_of(e)
    return v_add(pos, rotated(rot, v_mul(v, scale)))
```
