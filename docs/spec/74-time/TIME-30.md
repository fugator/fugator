---
type: rule
id: TIME-30
title: "WallTime minus WallTime über den Bereich hinaus"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-30 WallTime minus WallTime über den Bereich hinaus

> Liegt sie außerhalb ihres Bereichs, ist sie die nähere Grenze, mit einer Warnung zur Laufzeit.

Satz N102 zu P3 ([[ADR-0133]]). Anders als bei `ShowTime`, wo die Rechnung umläuft ([[TIME-07]]): Zeitpunkte, die Jahre auseinanderliegen, sind hier gewöhnlich, und aus „lange her“ darf nicht „gleich“ werden. Eine `Duration` fasst gut 420 Tage.

```fuga clean value=36310200.0
(seconds (- (wall-time 2026-12-24 12:00) (wall-time 2020-01-01 12:00)))
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga clean value=-36310200.0
(seconds (- (wall-time 2020-01-01 12:00) (wall-time 2026-12-24 12:00)))
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

An den Grenzen selbst:

```pycon
>>> [duration_of_micros(n).units == bound for n, bound in ((36310201 * 10**6, 36310201 * 254016000000), (36310202 * 10**6, 2**63 - 1), (-36310202 * 10**6, -2**63))]
[True, True, True]
```

Die Warnung zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]]).

## Modell

```python
def duration_of_micros(n):
    """n microseconds as a Duration; outside its range the nearer bound."""
    return Duration(max(-2**63, min(2**63 - 1, n * MICRO)))
```
