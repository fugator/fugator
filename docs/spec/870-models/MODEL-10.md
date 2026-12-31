---
type: rule
id: MODEL-10
title: "`Motion`"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-10 `Motion`

> Die Bibliothek hat den Record `Motion` mit den Feldern `name` vom Typ `String`, `step` vom Typ `Duration` und `poses` vom Typ `(List (List Pose))`.

Satz N10 ([[ADR-0200]]). Eine Bewegung ist eine Liste von Haltungen im gleichen Abstand ([[MODEL-21]]), eine Haltung eine Lage je Gelenk ([[MODEL-24]]). Welche Haltung zur Zeit `t` gilt, rechnet das Programm:

```fuga clean value=2.0
(let [b (Motion :name "gehen" :step (seconds 0.5) :poses [[(pose)] [(pose :scale 2.0)] [(pose)]])
      h (or-else (at b.poses (int (/ 0.6 (seconds b.step)))) (list Pose))
      p (or-else (at h 0) (pose))]
  p.scale)
```

```fuga finding=E-TYP-09@1
(let [b (Motion :name "gehen" :step 0.5 :poses [[(pose)]])] b.name)
```

## Modell

```python
library_record('Motion', {'name': STRING, 'step': DURATION, 'poses': list_type(list_type(POSE))})
```
