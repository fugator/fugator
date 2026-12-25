---
type: rule
id: TIME-34
title: "wall-time an einer Zeitumstellung"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-34 wall-time an einer Zeitumstellung

> Gibt es ihn wegen der Zeitumstellung nicht, ist es der erste Zeitpunkt danach; gibt es ihn zweimal, der erste.

Satz N106 zu P3 ([[ADR-0133]]). In Berlin springt die Uhr am 28.03.2027 von 2:00 auf 3:00, das ist um 1:00 UTC, und am 31.10.2027 von 3:00 auf 2:00 zurück, wieder um 1:00 UTC. 2:30 gibt es am ersten Tag nicht und am zweiten zweimal:

```pycon
>>> berlin = Zone(((-math.inf, 3600), (days_of(2027, 3, 28) * DAY + 3600 * 10**6, 7200), (days_of(2027, 10, 31) * DAY + 3600 * 10**6, 3600)))
>>> spring, autumn, half_past_two = Date(days_of(2027, 3, 28)), Date(days_of(2027, 10, 31)), TimeOfDay(9000 * 10**6)
>>> [str(moment_at(day, half_past_two, berlin)) for day in (spring, autumn)]
['2027-03-28T01:00:00Z', '2027-10-31T00:30:00Z']
>>> [str(x) for x in local(moment_at(spring, half_past_two, berlin), berlin)]
['2027-03-28', '03:00:00']
>>> [str(moment_at(spring, TimeOfDay(s * 10**6), berlin)) for s in (3600, 7199, 7200, 10799, 10800)]
['2027-03-28T00:00:00Z', '2027-03-28T00:59:59Z', '2027-03-28T01:00:00Z', '2027-03-28T01:00:00Z', '2027-03-28T01:00:00Z']
```

Ein Drehbuch nennt die Umstellungen in der Zeile, die die Uhr stellt, hinter dem Zeitpunkt, auf den sie sie stellt ([[74-time]]).

## Modell

```python
def moment_at(day, clock, zone):
    """The WallTime at which this time zone shows this day and time: the first where there are two, and where there is
    none, the point at which the clocks jump over it."""
    shown = day.days * DAY + clock.micros
    found = [shown - seconds * 10**6 for start, seconds in zone.offsets if zone.offset(shown - seconds * 10**6) == seconds * 10**6]
    return WallTime(min(found) if found else next(start for start, seconds in zone.offsets if start + zone.offset(start) > shown))
```
