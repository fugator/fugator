---
type: rule
id: CAM-03
title: "Camera"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# CAM-03 `Camera`

> Eine Kamera ist ein Wert vom Typ `Camera` mit den Feldern `eye`, `target` und `up` vom Typ `Vec3` und `fov`, `near` und `far` vom Typ `Float`.

Satz N3 ([[ADR-0094]], P10). Die Felder liest ein Feldpfad, auch weiter in einen Vektor hinein:

```fuga clean value=40.0
(let [c (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)]
  c.fov)
```

```fuga clean value=8.0
(let [c (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)]
  c.eye.z)
```

Ein anderes Feld hat sie nicht ([[TYPE-11]]), und `Camera` steht wie jeder Typ in einer Signatur:

```fuga finding=E-TYP-11@2
(let [c (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)]
  c.zoom)
```

```fuga clean value=1000.0
(defop weit [(c Camera)] -> Float c.far)
(weit (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0))
```

Eine Kamera zeigt sich als Record mit ihren Feldern in dieser Folge ([[ADR-0094]], T2):

```pycon
>>> show_value(run_ticks(read('(camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)'), 1, ())[0][0])
'(Camera :eye (0.0 0.0 8.0) :target (0.0 0.0 0.0) :up (0.0 1.0 0.0) :fov 40.0 :near 0.009999999776482582 :far 1000.0)'
```

## Modell

```python
CAMERA = Con('Camera')
CAMERA_FIELDS = {'eye': VEC3, 'target': VEC3, 'up': VEC3, 'fov': FLOAT, 'near': FLOAT, 'far': FLOAT}
LIBRARY_TYPES['Camera'] = CAMERA
LIBRARY_NAMES.append('Camera')
FIELD_TYPES.append(lambda whole, name, node, t: CAMERA_FIELDS.get(name) if whole == CAMERA else None)
```
