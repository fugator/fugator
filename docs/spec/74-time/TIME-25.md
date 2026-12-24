---
type: rule
id: TIME-25
title: "Die Teile einer TimeOfDay"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-25 Die Teile einer TimeOfDay

> Eine `TimeOfDay` hat die Felder `hour`, `minute` und `second` vom Typ `Int`.

Satz N97 zu P1 ([[ADR-0133]]).

```fuga clean value=30
(let [c 18:30] c.minute)
```

```fuga clean value=8
(let [c 08:00:05] c.hour)
```

```fuga clean value=5
(let [c 08:00:05] c.second)
```

„ab 18:30“ ist `(>= t.time 18:30)`, nicht `(and (>= t.time.hour 18) (>= t.time.minute 30))`: Das ist um 19:10 falsch (P3).

```fuga clean value=false
(let [c 19:10] (and (>= c.hour 18) (>= c.minute 30)))
```

```fuga finding=E-TYP-11@1
(let [c 18:30] c.micros)
```

## Modell

```python
FIELD_TYPES.append(lambda whole, name, node, t: INT if whole == TIME_OF_DAY and name in ('hour', 'minute', 'second') else None)
FIELDS.append(lambda value, name, run: dict(zip(('hour', 'minute', 'second'), parts_of_clock(value))).get(name) if isinstance(value, TimeOfDay) else None)
```
