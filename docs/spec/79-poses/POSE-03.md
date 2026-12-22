---
type: rule
id: POSE-03
title: "`turn`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-03 `turn`

> `(turn achse w)` ist die Drehung um die `Vec3` `achse` um den Winkel `w` im Bogenmaß: (cos(w/2), n.x·sin(w/2), n.y·sin(w/2), n.z·sin(w/2)) mit n = `(normalize achse)`.

Satz N3 ([[ADR-0105]], F2, P3). Der Winkel ist im Bogenmaß, wie bei `sin` und `cos` ([[MATH-09]]), und beide sind genau gerundet ([[NUM-20]]). Die Vierteldrehung um z dreht x zu y, rechtshändig ([[CAM-01]]):

```pycon
>>> first_value('(turn (vec3 0.0 0.0 1.0) 1.5707964)')
'(Quat :w 0.7071067690849304 :x 0.0 :y 0.0 :z 0.7071067690849304)'
>>> first_value('(place (pose :rot (turn (vec3 0.0 0.0 1.0) 1.5707964)) (vec3 1.0 0.0 0.0))')
'(5.960464477539063e-08 0.9999999403953552 0.0)'
```

Die Achse darf jede Länge haben, und jede ihrer drei Zahlen zählt:

```pycon
>>> first_value('(turn (vec3 1.0 2.0 2.0) 2.5)')
'(Quat :w 0.3153223693370819 :x 0.316328227519989 :y 0.632656455039978 :z 0.632656455039978)'
```

Ein Literal ohne Punkt wird ein `Float` ([[NUM-08]]); die Achse ist ein `Vec3`:

```fuga clean value=0.8775825500488281
(let [q (turn (vec3 0.0 0.0 2.0) 1)] q.w)
```

```fuga finding=E-TYP-09@1
(turn (vec2 0.0 1.0) 1.0)
```

```fuga finding=E-AUFRUF-01@1
(turn (vec3 0.0 0.0 1.0))
```

## Modell

```python
fixed_call('turn', (VEC3, FLOAT), QUAT)


@form('turn')
def eval_turn(node, env, run):
    axis, w = typed_values('turn', node, env, run)
    q = turn_about_nothing(axis)
    if q is None:
        half = f_mul(w, 0.5)
        q = quat_value((angle_function('cos', half), *v_mul(v_unit(axis.components), angle_function('sin', half))))
    return q
```
