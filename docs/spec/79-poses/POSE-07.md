---
type: rule
id: POSE-07
title: "Die Vorgaben von `pose`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-07 Die Vorgaben von `pose`

> Ohne `:pos` ist `pos` (0, 0, 0), ohne `:rot` ist `rot` (1, 0, 0, 0), ohne `:scale` ist `scale` 1.0.

Satz N6a ([[ADR-0105]], F2). `(pose)` ist die Pose, die nichts tut: Ein Punkt liegt mit ihr, wo er ohne sie läge ([[POSE-08]]).

```pycon
>>> first_value('(pose)')
'(Pose :pos (0.0 0.0 0.0) :rot (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0) :scale 1.0)'
>>> first_value('(pose :scale 2.0)')
'(Pose :pos (0.0 0.0 0.0) :rot (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0) :scale 2.0)'
>>> first_value('(pose :pos (vec3 0.0 0.0 -2.0) :rot (Quat :w 0.0 :x 1.0 :y 0.0 :z 0.0))')
'(Pose :pos (0.0 0.0 -2.0) :rot (Quat :w 0.0 :x 1.0 :y 0.0 :z 0.0) :scale 1.0)'
```

## Modell

```python
UNPOSED = {'pos': Vector((0.0, 0.0, 0.0)), 'rot': quat_value((1.0, 0.0, 0.0, 0.0)), 'scale': 1.0}
```
