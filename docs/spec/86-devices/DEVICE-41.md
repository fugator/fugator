---
type: rule
id: DEVICE-41
title: "Kein Unendlich von außen"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-41 Kein Unendlich von außen

> Ein Gerät liefert keinen Wert, in dem eine Zahl NaN oder unendlich ist.

Satz N41 zu `kern.md` 10.3 ([[ADR-0124]]). Der letzte Wert bleibt, auch wenn nur eine Zahl eines Records oder einer Liste nicht endlich ist. Eine Zahl, die für `Float` zu groß ist, ist auch keine:

```pycon
>>> a, = read('(OscIn a :port 9000 :out [(x Float :init 0.0) (xs (List Float) :init (list Float))])')
>>> delivered([a], '/x', [math.inf]), delivered([a], '/x', [math.nan]), delivered([a], '/x', [1e300]), delivered([a], '/xs', [0.5, math.nan])
([], [], [], [])
>>> [delivered([a], '/x', [x]) for x in (3.4028235677973362e38, 3.4028235677973366e38)]
[[('x', 3.4028234663852886e+38)], []]
>>> arduino, = read('(Serial a :device "COM3" :out [(wert Float :init 0.0)])')
>>> line_delivered(arduino, '1e999')
[]
```

## Modell

```python
def finite_single(x):
    """The Float nearest to a number from outside; None where it is not finite."""
    return single(x) if abs(x) < 2.0 ** 128 - 2.0 ** 103 else None
```
