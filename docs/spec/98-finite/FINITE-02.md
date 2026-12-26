---
type: rule
id: FINITE-02
title: "`finite?`"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-02 `finite?`

> `(finite? x)` ist wahr, wenn jede Zahl in `x` endlich ist.

Satz N21 zu P2 ([[ADR-0162]]), aus `ne-abschluss.md` 6.5 Punkt 1:

```fuga clean value=[true|false|false|false]
(let [u (/ 1.0 0.0)] [(finite? 1.0) (finite? u) (finite? (- u)) (finite? (- u u))])
```

```fuga clean value=[true|false|false]
(let [u (/ 1.0 0.0)] [(finite? (vec2 1.0 2.0)) (finite? (vec3 1.0 u 2.0)) (finite? (rgb 0.0 0.0 u))])
```

Über einem Bild je Texel:

```fuga clean value=2x1[false;true] size=2x1
(finite? (generate (rel 1.0) (fn [p] (/ 1.0 (- p.uv.x 0.25)))))
```

## Modell

```python
@form('finite?')
def eval_finite(node, env, run):
    (x,) = library_values(node, env, run)
    return is_finite(x)
```
