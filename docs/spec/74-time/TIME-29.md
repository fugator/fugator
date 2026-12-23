---
type: rule
id: TIME-29
title: "WallTime minus WallTime"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-29 WallTime minus WallTime

> Zwei `WallTime` voneinander abgezogen ergeben eine `Duration`.

Satz N101 zu P3 ([[ADR-0133]]). Wie alt eine Messung ist, die um 19:47:21,123 entstand, um 19:47:33 (F4):

```fuga clean value=11.876999855041504
(defrecord Messung (zeit WallTime) (temp Float))
(defop alter [(m Messung)] -> Float (seconds (- wall-clock m.zeit)))
(alter (Messung :zeit (or-else (parse-wall-time "1797965241123") wall-clock) :temp 21.5))
;; @ 0 wall-clock 2026-12-22T19:47:33+01:00
```

```fuga finding=E-TYP-09@1
(+ wall-clock wall-clock)
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga finding=E-TYP-09@1
(* wall-clock 2)
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

Zu einem Raster passt keine Zeit, wie bei den Zeiten der Show; sie ist kein Texel-Typ ([[RASTER-90]]):

```fuga finding=E-TYP-09@1 size=1x1
(output main (+ (generate (rel 1.0) (fn [p] 1.0)) wall-clock))
;; @ 0 wall-clock 2026-12-22T18:30:00Z
```

```fuga finding=E-TYP-09@1 size=1x1
(output main (- wall-clock (generate (rel 1.0) (fn [p] 1.0))))
;; @ 0 wall-clock 2026-12-22T18:30:00Z
```

## Modell

```python
def wall_pair(head, a, b, node, t):
    """+ and - with the times of the wall clock: WallTime - WallTime and TimeOfDay - TimeOfDay a Duration, WallTime ± Duration a WallTime."""
    A, B = seen(a, t), seen(b, t)
    if head == '-' and A == B and A in (WALL_TIME, TIME_OF_DAY):
        return DURATION
    if (A, B) == (WALL_TIME, DURATION) and head in ('+', '-') or (A, B) == (DURATION, WALL_TIME) and head == '+':
        return WALL_TIME
    return None


def wall_value(head, a, b):
    if isinstance(a, (WallTime, TimeOfDay)) and isinstance(b, type(a)):
        return duration_of_micros(a.micros - b.micros)
    if isinstance(a, Duration) and isinstance(b, WallTime):
        return later(b, a)
    return later(a, b if head == '+' else Duration(-b.units)) if isinstance(a, WallTime) and isinstance(b, Duration) else None


TYPE_PAIRS.append(wall_pair)
PAIRS[:0] = [wall_value]          # before the times of the show, which know no other
ARITHMETIC.update({'WallTime', 'TimeOfDay'})
```
