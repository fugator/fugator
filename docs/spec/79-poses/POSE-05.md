---
type: rule
id: POSE-05
title: "`Pose`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-05 `Pose`

> Die Bibliothek hat den Record `Pose` mit den Feldern `pos` vom Typ `Vec3`, `rot` vom Typ `Quat` und `scale` vom Typ `Float`.

Satz N5 ([[ADR-0105]], F2, Antwort A). Ort, Drehung und eine Größe für alle Achsen: Mit einer Größe ist `compose` zweier Posen wieder eine Pose, ein Strich bleibt rund und `.u` der Anteil der Länge (F2, „Eine Größe, nicht drei“). Eine Pose zeigt sich mit ihren Feldern in dieser Folge, die Drehung darin als `Quat`:

```pycon
>>> first_value('(pose :pos (vec3 1.0 2.0 3.0) :scale 2.0)')
'(Pose :pos (1.0 2.0 3.0) :rot (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0) :scale 2.0)'
```

Ein Feldpfad liest weiter in den Ort und in die Drehung hinein ([[LET-07]]):

```fuga clean value=3.0
(let [e (pose :pos (vec3 1.0 2.0 3.0))] e.pos.z)
```

```fuga clean value=1.0
(let [e (pose)] e.rot.w)
```

Ein Feld wie `yaw` hat sie nicht ([[REC-04]]):

```fuga finding=E-TYP-11@1
(let [e (pose)] e.yaw)
```

## Modell

```python
library_record('Pose', {'pos': VEC3, 'rot': QUAT, 'scale': FLOAT})
```
