---
type: rule
id: TIME-35
title: "Eq, Ord und Hash"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-35 Eq, Ord und Hash

> `WallTime`, `Date` und `TimeOfDay` haben `Eq`, `Ord` und `Hash`.

Satz N107 zu P3 ([[ADR-0133]]).

```fuga clean value=true
(< 08:00 18:30)
```

```fuga clean value=true
(and (= 2026-12-24 2026-12-24) (< 2026-12-24 2027-01-01))
```

```fuga clean value=true
(>= wall-clock.time 18:00)
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga finding=E-TYP-09@1
(< 18:30 2026-12-24)
```

Aus welchen Wörtern [[RAND-06]] sie mischt, sagt [[TIME-48]].

## Modell

```python
EQUAL.update(CALENDAR)
ORDERED.update(CALENDAR)
```
