---
type: rule
id: POSE-15
title: "`project`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-15 `project`

> `(project p e :camera c)` sucht den Punkt der Ebene z = 0 der Pose `e`, an dem die Kamera `c` zeigt, was die Kamera ohne Angabe bei der `Vec2` `p` zeigt.

Satz N14 ([[ADR-0105]], F5). Der Punkt des Stifts `p` ist eine Lage in der Welt der Kamera ohne Angabe ([[CAM-08]], Z5 in [[ADR-0094]]), also eine Stelle des Displays; `project` sucht, was die Kamera `c` an derselben Stelle zeigt, auf der Ebene des Bilds mit der Pose `e`. Ohne Kamera und ohne Pose ist es der Punkt selbst mit der Dicke 1, wie in SZ-16 (Z8):

```pycon
>>> first_value('(project (vec2 0.5 0.25) (pose))')
'(Some (Hit :pos (0.5 0.25) :scale 1.0))'
```

Steht die Ebene doppelt so weit weg, rückt der Punkt in ihr doppelt so weit nach außen, und eine Dicke am Display ist dort doppelt so dick ([[POSE-19]], [[POSE-20]]):

```pycon
>>> first_value('(project (vec2 0.5 0.25) (pose :pos (vec3 0.0 0.0 -8.0)))')
'(Some (Hit :pos (1.0 0.5) :scale 2.0))'
```

Der Punkt ist eine `Vec2`, die Pose eine `Pose`, `:camera` eine `Camera` ([[CAM-03]]); das Ergebnis ist eine `Option` ([[POSE-18]]):

```fuga finding=E-TYP-09@1
(project (vec3 0.5 0.25 0.0) (pose))
```

```fuga finding=E-TYP-09@1
(project (vec2 0.5 0.25) (vec3 1.0 0.0 0.0))
```

```fuga finding=E-AUFRUF-01@1
(project (vec2 0.5 0.25))
```

```fuga finding=E-TYP-09@1
(project (vec2 0.5 0.25) (pose) :camera 1.0)
```

```fuga finding=E-TYP-11@1
(let [h (project (vec2 0.5 0.25) (pose))] h.pos)
```

## Modell

```python
library_calls('project')


@typer('project')
def type_project(node, t):
    parts = named_call('project', node, t, 2, (), (':camera',))
    if parts is None:
        return option(HIT)
    (p, e), options = parts
    t.expect(VEC2, type_of(p, t), p, 'der Punkt von project')
    t.expect(POSE, type_of(e, t), e, 'die Pose von project')
    if ':camera' in options:
        t.expect(CAMERA, type_of(options[':camera'], t), options[':camera'], ':camera von project')
    return option(HIT)


@form('project')
def eval_project(node, env, run):
    (p, e), options = call_parts(node)
    camera = arrived(evaluate(options[':camera'], env, run), CAMERA, node) if ':camera' in options else None
    return met(view_for(camera, node), arrived(evaluate(p, env, run), VEC2, node), arrived(evaluate(e, env, run), POSE, node))
```
