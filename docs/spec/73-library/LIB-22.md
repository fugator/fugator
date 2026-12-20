---
type: rule
id: LIB-22
title: "Bei Gleichstand die gerade"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-22 Bei Gleichstand die gerade

> Liegt eine Zahl genau zwischen zwei ganzen, geben `round` und `round-int` die gerade.

Satz N22 zu P8 ([[ADR-0088]]), die Rundung von [[NUM-10]] und die von `round` in WGSL.

```fuga clean value=2.0
(round 2.5)
```

```fuga clean value=-2.0
(round -2.5)
```

```fuga clean value=0
(round-int -0.5)
```

## Modell

```python
def nearest_int(x):
    """The nearest integer to x; between two, the even one."""
    below = math.floor(x)
    rest = x - below
    return below + 1 if rest > 0.5 or rest == 0.5 and below % 2 == 1 else below
```
