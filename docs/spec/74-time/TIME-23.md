---
type: rule
id: TIME-23
title: "Tag und Uhrzeit eines WallTime"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-23 Tag und Uhrzeit eines WallTime

> `t.date` und `t.time` sind der Tag und die Uhrzeit eines `WallTime` in der Zeitzone, auf die der Rechner zu Beginn des Ticks gestellt ist.

Satz N95 zu P1, W6 ([[ADR-0133]]). Um 18:47:21 UTC ist es in Berlin 19:47:21; die Zone eines Beispiels ist die der Zeile, die die Uhr stellt:

```fuga clean value=2026-12-22
wall-clock.date
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga clean value=19:47:21
wall-clock.time
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

Eine halbe Stunde später ist in einer anderen Zone schon der nächste Tag:

```fuga clean value=2026-12-23
wall-clock.date
;; @ 0 wall-clock 2026-12-23T00:17:21+05:30
```

Ein anderes Feld hat er nicht, und wo die Zone unbekannt ist, hält das Modell an wie an der Uhr:

```fuga finding=E-TYP-11@1
wall-clock.hour
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

Wer den Tag oder die Uhrzeit eines Zeitpunkts liest, liest die Zone des Rechners und ist nicht umgebungsfrei:

```fuga finding=E-FREI-01@2
(defop tag [(z WallTime)] -> Date z.date)
(Stored s :type Date :else (let [f tag] 2026-12-24))
1
```

```fuga clean value=1
(defop vorbei [(z WallTime)] -> Bool (< z z))
(Stored s :type Date :else (let [f vorbei] 2026-12-24))
1
```

## Modell

```python
def zone_read(node, t):
    """A place that reads the time zone of the computer."""
    t.facts.note('zone-reads', node)


def wall_time_field(whole, name, node, t):
    if whole != WALL_TIME or name not in ('date', 'time'):
        return None
    zone_read(node, t)
    return DATE if name == 'date' else TIME_OF_DAY


def local(moment, zone):
    """(the day, the time of day) of a WallTime in this time zone."""
    days, micros = divmod(moment.micros + zone.offset(moment.micros), DAY)
    return Date(days), TimeOfDay(micros)


FIELD_TYPES.append(wall_time_field)
FIELDS.append(lambda value, name, run: local(value, zone_of(run))[name == 'time'] if isinstance(value, WallTime) else None)
READERS.append(lambda facts: typing(facts) and [(n.line, n.path, 'die Zeitzone') for n in facts.notes.get('zone-reads', [])])
```
