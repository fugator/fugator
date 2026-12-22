---
type: rule
id: POSE-01
title: "`cross`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-01 `cross`

> `(cross a b)` zweier `Vec3` ist (a.y·b.z − a.z·b.y, a.z·b.x − a.x·b.z, a.x·b.y − a.y·b.x), jedes Produkt und jede Differenz einzeln gerundet.

Satz N1 ([[ADR-0105]], F2, Antwort 1 auf [[NR-102]]). Die Reihenfolge ist die, mit der [[CAM-06]] schon r = f × `up` rechnet (P22 von [[ADR-0094]]), und das Modell nimmt dafür dieselbe Hilfe. x mal y ist z, andersherum −z, rechtshändig ([[CAM-01]]); f × `up` der Kamera ohne Angabe gibt dieselben Bits wie r in [[CAM-06]], mit −0.0 in der Mitte:

```pycon
>>> [first_value(f'(cross (vec3 {a}) (vec3 {b}))') for a, b in [('1.0 0.0 0.0', '0.0 1.0 0.0'), ('0.0 1.0 0.0', '1.0 0.0 0.0'), ('0.0 0.0 -1.0', '0.0 1.0 0.0')]]
['(0.0 0.0 1.0)', '(0.0 0.0 -1.0)', '(1.0 -0.0 0.0)']
```

Jedes Produkt und jede Differenz ist einzeln gerundet: (0.1, 0.2, 0.3) × (0.4, 0.5, 0.6) gibt in binary32 (−0.030000001, 0.060000002, −0.030000005), nicht dreimal dieselbe Zahl, wie es genau gerechnet wäre (−0.03, 0.06, −0.03):

```pycon
>>> first_value('(cross (vec3 0.1 0.2 0.3) (vec3 0.4 0.5 0.6))')
'(-0.030000001192092896 0.06000000238418579 -0.030000004917383194)'
```

Zwei `Vec2` haben kein Kreuzprodukt, ebenso wenig ein `Vec3` und ein `Vec2`:

```fuga finding=E-TYP-09@1
(cross (vec2 1.0 0.0) (vec2 0.0 1.0))
```

```fuga finding=E-TYP-09@1
(cross (vec3 1.0 0.0 0.0) (vec2 0.0 1.0))
```

```fuga clean value=-1.0
(let [z (cross (vec3 0.0 1.0 0.0) (vec3 1.0 0.0 0.0))] z.z)
```

## Modell

```python
fixed_call('cross', (VEC3, VEC3), VEC3)


@form('cross')
def eval_cross(node, env, run):
    a, b = library_values('cross', node, env, run)
    return Vector(v_cross(a.components, b.components))
```
