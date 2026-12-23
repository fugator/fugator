---
type: rule
id: POSE-06
title: "`pose`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-06 `pose`

> `(pose :pos p :rot q :scale s)` ist die Pose mit diesen Feldern.

Satz N6 ([[ADR-0105]], F2). Die drei Parameter sind benannt und haben Vorgaben ([[POSE-07]]), also darf jeder fehlen ([[DEFOP-34]]); ein Parameter, den `pose` nicht hat, und ein Argument ohne Namen sind `E-AUFRUF-01`:

```fuga clean value=2.0
(let [e (pose :pos (vec3 1.0 2.0 3.0) :rot (Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0) :scale 2.0)]
  (+ e.rot.z e.pos.x))
```

```fuga finding=E-AUFRUF-01@1
(pose :size 2.0)
```

```fuga finding=E-AUFRUF-01@1
(pose (vec3 1.0 2.0 3.0))
```

Der Ort ist ein `Vec3`, die Größe ein `Float`; ein Literal ohne Punkt wird einer ([[NUM-08]]):

```fuga finding=E-TYP-09@1
(pose :pos (vec2 1.0 0.0))
```

```fuga clean value=2.0
(let [e (pose :scale 2)] e.scale)
```

An einem Raster als Größe hält das Modell an, wie an einem in einem Feld eines Records (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x2
(let [e (pose :scale (generate (rel 1.0) (fn [p] 1.0)))] e.scale)
```

## Modell

```python
library_calls('pose')


@typer('pose')
def type_pose(node, t):
    parts = named_call('pose', node, t, 0, (), (':pos', ':rot', ':scale'))
    if parts is None:
        return ANY
    for word, value in parts[1].items():
        t.expect(LIBRARY_RECORDS['Pose'][word[1:]], type_of(value, t), value.line, f'{word} von pose')
    return POSE


@form('pose')
def eval_pose(node, env, run):
    given = {word[1:]: evaluate(value, env, run) for word, value in call_parts(node)[1].items()}
    for check in BUILDING:
        check('pose', given.values(), node)
    return Record('Pose', tuple((name, given[name] if name in given else UNPOSED[name]) for name in LIBRARY_RECORDS['Pose']))
```
