---
type: rule
id: MATH-21
title: "`angle-of`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-21 `angle-of`

> `(angle-of v)` ist `(atan2 v.y v.x)` des `Vec2` `v`.

Satz N16 zu P5 ([[ADR-0107]]). 26-schwarm dreht jeden Vogel in die Richtung seiner Geschwindigkeit, `(rotate v.pos (angle-of b.vel))`; ein Vogel, der steht, schaut nach rechts, denn `(atan2 0.0 0.0)` ist 0.0 ([[MATH-22]]).

```fuga clean value=0.0
(angle-of (vec2 0.0 0.0))
```

```fuga clean value=3.1415927410125732
(angle-of (vec2 -2.0 0.0))
```

Ein Vogel, der nach oben fliegt, schaut nach oben, und einer, der nach rechts unten fliegt, dorthin:

```fuga clean value=1.5707963705062866
(angle-of (vec2 0.0 1.0))
```

```fuga clean value=-0.7853981852531433
(angle-of (vec2 1.0 -1.0))
```

```fuga finding=E-TYP-09@1
(angle-of (vec3 1.0 0.0 0.0))
```

## Modell

```python
TYPERS['angle-of'] = lambda node, t: typed_call('angle-of', node, t, (VEC2,), FLOAT)


@form('angle-of')
def eval_angle_of(node, env, run):
    (v,) = library_values('angle-of', node, env, run)
    x, y = components(v)
    return angle_to(y, x)
```
