---
type: rule
id: TIME-33
title: "wall-time"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-33 wall-time

> `(wall-time d c)` ist der `WallTime` am Tag `d` um `c` in der Zeitzone des Rechners.

Satz N105 zu P3 ([[ADR-0133]]). Für einen Countdown zieht man `wall-clock` davon ab. In einer Zone eine Stunde vor UTC ist es 18:00, wenn es in UTC 17:00 ist:

```fuga clean value=2026-12-24T17:00:00Z
(wall-time 2026-12-24 18:00)
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga clean value=10.0
(seconds (- (wall-time 2026-12-24 18:00) wall-clock))
;; @ 0 wall-clock 2026-12-24T17:59:50+01:00
```

```fuga finding=E-TYP-09@1
(wall-time 18:00 2026-12-24)
;; @ 0 wall-clock 2026-12-24T17:59:50+01:00
```

`wall-time` liest die Zone des Rechners und ist nicht umgebungsfrei:

```fuga finding=E-FREI-01@1
(Stored s :type WallTime :else (wall-time 2026-12-24 18:00))
(stored s)
```

## Modell

```python
def reading_the_zone(name, params, result):
    """A name of this chapter whose value depends on the time zone of the computer."""
    list_signature(name, params, result)
    typed = TYPERS[name]

    def typed_reader(node, t):
        zone_read(node, t)
        return typed(node, t)
    TYPERS[name] = typed_reader


reading_the_zone('wall-time', [DATE, TIME_OF_DAY], WALL_TIME)


@form('wall-time')
def eval_wall_time(node, env, run):
    day, clock = library_values('wall-time', node, env, run)
    return moment_at(day, clock, zone_of(run))
```
