---
type: rule
id: TIME-26
title: "Weekday"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-26 Weekday

> `Weekday` ist das Enum mit den Fällen `(Monday)` bis `(Sunday)`.

Satz N98 zu P1 ([[ADR-0133]]). Der 24.12.2026 ist ein Donnerstag:

```fuga clean value=true
(let [d 2026-12-24] (is d.weekday Thursday))
```

```fuga clean value="Montag",""
(match wall-clock.date.weekday
  ((Monday) (if (= wall-clock.time 00:00) "Montag" ""))
  (_ "sonst"))
;; @ 0 wall-clock 2026-12-21T00:00:00+01:00
```

```pycon
>>> WEEKDAYS
('Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday')
```

## Modell

```python
WEEKDAYS = ('Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday')
of_the_library('time', f"(defenum Weekday {' '.join(f'({day})' for day in WEEKDAYS)})")
```
