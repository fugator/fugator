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

Satz N3 ([[ADR-0105]], F2, P3). Der Winkel ist im Bogenmaß, wie `sin` und `cos` nach der Empfehlung von Bibliothek Teil 2. Welche Bits `sin` und `cos` auf der CPU geben, ist offen, und dort hält das Modell an ([[NR-77]]). Mit korrekt gerundetem `sin` und `cos` wäre die Vierteldrehung um z (0.70710677, 0, 0, 0.70710677), und `place` damit legt (1, 0, 0) bei (0.00000006, 0.99999994, 0): x dreht zu y, rechtshändig ([[CAM-01]]).

```fuga clean open=NR-77
(turn (vec3 0.0 0.0 1.0) 1.5707964)
```

Ein Literal ohne Punkt wird ein `Float` ([[NUM-08]]); die Achse ist ein `Vec3`:

```fuga clean open=NR-77
(turn (vec3 0.0 0.0 2.0) 1)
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
    axis, w = library_values('turn', node, env, run)
    q = turn_about_nothing(axis)
    if q is None:
        open_question('NR-77', f'sin und cos für turn in Zeile {node.line}')
    return q
```
