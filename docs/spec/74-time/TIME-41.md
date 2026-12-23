---
type: rule
id: TIME-41
title: "Zeit als Text von außen"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-41 Zeit als Text von außen

> Als Text liest der Host einen `WallTime`, einen `Date` und eine `TimeOfDay` in den Formen der Tabelle unten.

Satz N114 zu P2 ([[ADR-0133]]). Die Tabelle steht in [[74-time]]. Ohne Zone gilt die des Rechners, in Berlin im Winter eine Stunde vor UTC:

```pycon
>>> winter = Zone(((-math.inf, 3600),))
>>> [str(moment_written(s, winter)) for s in ('2026-12-22 19:47', '22.12.2026 19:47', '2026-12-22T19:47:21.123', '1.2.2027T9:05:00')]
['2026-12-22T18:47:00Z', '2026-12-22T18:47:00Z', '2026-12-22T18:47:21.123Z', '2027-02-01T08:05:00Z']
>>> [str(moment_written(s, winter)) for s in ('2026-12-22T19:47:21Z', '2026-12-22 19:47+05:30', '2026-12-22 19:47:21.5-03:00', '1797965241')]
['2026-12-22T19:47:21Z', '2026-12-22T14:17:00Z', '2026-12-22T22:47:21.5Z', '2026-12-22T18:47:21Z']
>>> [moment_written(s, winter) for s in ('2026-12-22', '19:47', '12/24/2026 19:47', '2026-12-22  19:47', '2026-12-22 24:00', '2026-12-22 19:47.5', '2026-12-22 19:47+25:00', '2026-12-22 19:47+01:60', '2026-02-30 19:47', 'morgen')]
[None, None, None, None, None, None, None, None, None, None]
```

Tag und Uhrzeit allein; `03/04/2026` kann zwei Tage sein und ist darum keiner:

```pycon
>>> [str(any_day_written(s)) for s in ('2026-12-24', '24.12.2026', '1.2.2027', '01.02.2027', '2026-1-2', '31.2.2027', '03/04/2026', '24.12.26', '024.12.2026')]
['2026-12-24', '2026-12-24', '2027-02-01', '2027-02-01', 'None', 'None', 'None', 'None', 'None']
>>> [str(any_time_written(s)) for s in ('18:30', '8:30', '08:00:05', '24:00', '18.30', '18:3')]
['18:30:00', '08:30:00', '08:00:05', 'None', 'None', 'None']
```

Die Ziffern sind `0` bis `9`:

```pycon
>>> any_time_written('١٨:٣٠'), any_day_written('٢٤.١٢.٢٠٢٦')
(None, None)
```

## Modell

```python
def any_day_written(text):
    """The Date a text from outside writes: yyyy-mm-dd or d.m.yyyy; None where there is none such."""
    day, month, year = (*text.split('.'), '', '')[:3]
    if text.count('.') != 2 or len(year) != 4 or not all(of_digits(part) for part in (day, month, year)) or max(len(day), len(month)) > 2:
        return day_written(text)
    return day_of(int(year), int(month), int(day))


def any_time_written(text):
    """The TimeOfDay a text from outside writes: h:mm or h:mm:ss."""
    return time_written('0' + text if text[1:2] == ':' else text)


def moment_written(text, zone):
    """The WallTime a text from outside writes: a day, T or a space, a time of day, a fraction of a second behind its
    seconds, and Z, +hh:mm, -hh:mm or nothing for this time zone; or a number (TIME-40)."""
    if is_number(Atom(text, None)):
        return moment_of_number(text)
    day, _, rest = text.partition('T' if 'T' in text else ' ')
    rest, zone = zone_behind(rest, zone)
    clock, point, fraction = rest.partition('.')
    day, at = any_day_written(day), any_time_written(clock)
    if None in (day, at, zone) or point and not (clock.count(':') == 2 and of_digits(fraction)):
        return None
    return moment_at(day, TimeOfDay(at.micros + nearest_whole(int(fraction or 0) * 10**6, 10**len(fraction))), zone)


def zone_behind(text, zone):
    """(the text before Z, +hh:mm or -hh:mm, that time zone); without one the text and this zone, None for one that is
    no offset."""
    if text.endswith('Z'):
        return text[:-1], fixed_zone(0)
    if text[-6:-5] not in ('+', '-'):
        return text, zone
    away = time_written(text[-5:])
    return text[:-6], None if away is None else fixed_zone(away.micros // 10**6 * (-1 if text[-6] == '-' else 1))
```
