---
type: rule
id: CAM-04
title: "camera"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# CAM-04 `camera`

> `(camera :eye e :target t :up u :fov w)` ist die Kamera am Ort `e`, die auf `t` blickt, mit `u` als Richtung nach oben und dem Öffnungswinkel `w` in der Höhe, in Grad.

Satz N4a ([[ADR-0094]], P10). Etwa die Kamera, die `draw` ohne `:camera` nimmt ([[CAM-08]]): Mit dem Öffnungswinkel 14.25° ist 2 tan(7,125°) bis auf Bruchteile 1/4:

```fuga clean value=7.125
(let [c (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 14.25)]
  (/ c.fov 2.0))
```

Die vier Parameter sind benannt und ohne Vorgabe, also Pflicht ([[DEFOP-34]]); ein Parameter, den `camera` nicht hat, und ein Argument ohne Namen sind es auch:

```fuga finding=E-AUFRUF-01@1
(camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0))
```

```fuga finding=E-AUFRUF-01@1
(camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0 :zoom 2.0)
```

```fuga finding=E-AUFRUF-01@1
(camera (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)
```

Auch Argumente, die nicht passen, bekommen ihre Typen, wie die Teile einer Form, die falsch geschrieben ist ([[54-types]]): Ein Argument ohne Namen, eine Rechnung aus `Int` und `Bool`, ist ein zweiter Befund:

```fuga finding=E-AUFRUF-01@1,E-TYP-09@1
(camera (+ 1 true) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)
```

Die Lagen sind `Vec3`, der Winkel ist ein `Float`; ein Literal ohne Punkt wird einer ([[NUM-08]]):

```fuga finding=E-TYP-09@1
(camera :eye (vec2 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)
```

```fuga clean value=40.0
(let [c (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40)]
  c.fov)
```

## Modell

```python
library_calls('camera')


@typer('camera')
def type_camera(node, t):
    parts = named_call('camera', node, t, 0, (':eye', ':target', ':up', ':fov'), (':near', ':far'))
    if parts is None:
        return ANY
    for word, value in parts[1].items():
        t.expect(CAMERA_FIELDS[word[1:]], type_of(value, t), value.line, f'{word} von camera')
    return CAMERA


@form('camera')
def eval_camera(node, env, run):
    given = {word[1:]: evaluate(value, env, run) for word, value in call_parts(node)[1].items()}
    for check in BUILDING:
        check('Camera', given.values(), node)
    return Record('Camera', tuple((name, given[name] if name in given else UNNAMED[name]) for name in CAMERA_FIELDS))
```
