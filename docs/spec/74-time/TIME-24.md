---
type: rule
id: TIME-24
title: "Die Teile eines Date"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-24 Die Teile eines Date

> Ein `Date` hat die Felder `year`, `month` und `day` vom Typ `Int` und `weekday` vom Typ `Weekday`.

Satz N96 zu P1 ([[ADR-0133]]).

```fuga clean value=12
(let [d 2026-12-24] d.month)
```

```fuga clean value=2026
(let [d 2026-12-24] d.year)
```

```fuga clean value=24
(let [d 2026-12-24] d.day)
```

```fuga clean value=(Thursday)
(let [d 2026-12-24] d.weekday)
```

```fuga finding=E-TYP-11@1
(let [d 2026-12-24] d.hour)
```

## Modell

```python
FIELD_TYPES.append(lambda whole, name, node, t: {'year': INT, 'month': INT, 'day': INT, 'weekday': Con('Weekday')}.get(name) if whole == DATE else None)
FIELDS.append(lambda value, name, run: dict(zip(('year', 'month', 'day'), civil(value.days)), weekday=weekday(value)).get(name) if isinstance(value, Date) else None)


def weekday(day):
    """1970-01-01 was a Thursday."""
    return Case(WEEKDAYS[(day.days + 3) % 7], ())
```
