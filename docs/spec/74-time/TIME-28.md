---
type: rule
id: TIME-28
title: "Ein Blatt, das ein Tag ist"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-28 Ein Blatt, das ein Tag ist

> Ein Blatt `jjjj-mm-tt` ist ein `Date`, wenn es diesen Tag gibt.

Satz N100 zu F3 ([[ADR-0133]]).

```fuga clean value=2028-02-29
2028-02-29
```

```fuga finding=E-BLATT-01@1
(let [a 2026-02-30] 1)
```

```fuga finding=E-BLATT-01@1
(let [a 2026-13-01] 1)
```

```fuga finding=E-BLATT-01@1
(let [a 2026-00-01] 1)
```

```fuga finding=E-BLATT-01@1
(let [a 2026-12-00] 1)
```

```fuga finding=E-BLATT-01@1
(let [a 2026-12-1] 1)
```

Was heute ist, fragt man mit `=`:

```fuga clean value="geschlossen"
(if (= wall-clock.date 2026-12-24) "geschlossen" "offen")
;; @ 0 wall-clock 2026-12-24T09:00:00+01:00
```

## Modell

```python
def day_of(year, month, day):
    """The Date of these three numbers; None where the calendar has none such."""
    if not 1 <= month <= 12 or day < 1 or civil(days_of(year, month, day))[1] != month:
        return None
    return Date(days_of(year, month, day))


def day_written(text):
    """The Date a text writes as yyyy-mm-dd; None where there is none such."""
    parts = text.split('-')
    if [len(part) for part in parts] != [4, 2, 2] or not all(of_digits(part) for part in parts):
        return None
    return day_of(*map(int, parts))


LEAVES['Date'] = day_written
```
