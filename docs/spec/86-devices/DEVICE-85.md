---
type: rule
id: DEVICE-85
title: "Eine Helligkeit als Kanal"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-85 Eine Helligkeit als Kanal

> Ein Element vom Typ `Float` setzt seinen Kanal auf `(round-int (* 255.0 x))`, mit `x` auf 0.0 bis 1.0 begrenzt.

Satz N85 zu P13 ([[ADR-0124]]). 0.5 wird 128 ([[LIB-22]]).

```pycon
>>> [levels_of(x) for x in (0.0, 0.5, 1.0, -0.25, 1.75, 0.2)]
[[0], [128], [255], [0], [255], [51]]
```

## Modell

```python
def levels_of(x):
    """The channels a lamp gets for a Float, a Color or an Int; None for one that is not finite (DEVICE-99)."""
    if isinstance(x, int):
        return [min(255, max(0, x))]
    parts = x.channels[:3] if isinstance(x, Color) else (x,)
    return [nearest_int(single(255.0 * min(1.0, max(0.0, c)))) if math.isfinite(c) else None for c in parts]
```
