---
type: rule
id: POSE-14
title: "`Hit`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-14 `Hit`

> Die Bibliothek hat den Record `Hit` mit den Feldern `pos` vom Typ `Vec2` und `scale` vom Typ `Float`.

Satz N13 ([[ADR-0105]], F5, P11). Was `project` gibt ([[POSE-15]]): die Stelle auf der Ebene einer Pose, in deren Einheiten, und den Faktor, mit dem eine Dicke am Display zur Dicke dort wird. Ein Record statt zweier Operatoren, die denselben Strahl zweimal rechneten:

```fuga clean value=0.25
(match (project (vec2 0.5 0.25) (pose)) ((Some h) h.pos.y) (_ 0.0))
```

```fuga finding=E-TYP-11@1
(match (project (vec2 0.5 0.25) (pose)) ((Some h) h.depth) (_ 0.0))
```

## Modell

```python
library_record('Hit', {'pos': VEC2, 'scale': FLOAT})
```
