---
type: rule
id: RASTER-18
title: "(rel k) ist die Bezugsgröße mal k"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# RASTER-18 (rel k) ist die Bezugsgröße mal k

> `(rel k)` ist die Bezugsgröße mal k in jeder Richtung, in binary32 gerechnet und abgerundet, mindestens 1.

Satz N20 zu P7 ([[ADR-0058]]). `(rel 0.5)` ist bei 1921 × 1081 genau 960 × 540, `(rel 0.0001)` bei 1920 × 1080 genau 1 × 1:

```fuga clean value=960x540 size=1921x1081
(rel 0.5)
```

```fuga clean value=1x1 size=1920x1080
(rel 0.0001)
```

Gerechnet wird in binary32: 0.1 ist dort 0.100000001490116…, und 0.1 mal 30 ist 3.0000000447…, gerundet auf binary32 genau 3.0; abgerundet bleibt 3. Bei 10 ist es 1.0000000149…, gerundet 1.0:

```fuga clean value=3x1 size=30x10
(rel 0.1)
```

Mindestens 1 gilt auch für ein k unter null; ein `Int` als k nehmen die Typen nicht an:

```fuga clean value=1x1 size=4x2
(rel -2.0)
```

```fuga clean open=raster-signatures size=4x2
(rel 1)
```

## Modell

```python
@form('rel')
def eval_rel(node, env, run):
    k = evaluate(node.items[1], env, run)
    if not isinstance(k, float):
        not_modelled('raster-signatures', f'rel in Zeile {node.line} mit {show_value(k)}')
    return Size(scaled_size(run.size, k))


def scaled_size(size, k):
    """This size times k in each direction, computed in binary32 and rounded down, at least 1; also under :scale (RASTER-80)."""
    return tuple(max(1, math.floor(float_result(n * k, f'(rel {k}) bei {n}'))) for n in size)
```
