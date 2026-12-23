---
type: rule
id: TIME-21
title: "WallTime, Date und TimeOfDay"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-21 WallTime, Date und TimeOfDay

> Die Bibliothek hat die Typen `WallTime`, einen Zeitpunkt in ganzen Mikrosekunden seit dem 1.1.1970, 0 Uhr UTC, in 64 Bit, `Date`, einen Tag des Kalenders, und `TimeOfDay`, eine Uhrzeit in ganzen Mikrosekunden seit 0 Uhr.

Satz N93 zu F4 ([[ADR-0133]]). Karte 4: Ein Zeitpunkt der Wanduhr ist etwas anderes als einer der Show ([[TIME-01]]). Der 22.12.2026, 18:47:21 UTC, liegt 1.797.965.241 Sekunden nach dem 1.1.1970; das Modell zeigt einen `WallTime` in UTC. Gezählt wird nach dem gregorianischen Kalender, auch vor seiner Einführung.

```pycon
>>> WallTime(1797965241_000000), Date(20809), TimeOfDay(67641_000000)
(WallTime(micros=1797965241000000), Date(days=20809), TimeOfDay(micros=67641000000))
>>> [str(x) for x in (WallTime(1797965241_000000), WallTime(1797965241_123000), Date(20809), TimeOfDay(67641_000000))]
['2026-12-22T18:47:21Z', '2026-12-22T18:47:21.123Z', '2026-12-22', '18:47:21']
>>> [civil(d) for d in (-719468, -1, 0, 11323, 19782, 20809)]
[(0, 3, 1), (1969, 12, 31), (1970, 1, 1), (2001, 1, 1), (2024, 2, 29), (2026, 12, 22)]
```

Alle 400 Jahre wiederholt sich der Kalender. Tag für Tag nachgezählt stimmen Zahl und Tag über eine solche Spanne:

```pycon
>>> laenge = lambda jahr, monat: 28 + (jahr % 4 == 0 and jahr % 100 != 0 or jahr % 400 == 0) if monat == 2 else 30 + (monat in (1, 3, 5, 7, 8, 10, 12))
>>> tage = [(jahr, monat, tag) for jahr in range(1600, 2005) for monat in range(1, 13) for tag in range(1, laenge(jahr, monat) + 1)]
>>> all(civil(n) == tag and days_of(*tag) == n for n, tag in enumerate(tage, days_of(1600, 1, 1)))
True
```

Als Typ eines Felds steht jeder der drei da wie `Duration`:

```fuga clean value=2026-12-24
(defrecord Termin (tag Date) (um TimeOfDay))
(let [t (Termin :tag 2026-12-24 :um 18:00)] t.tag)
```

Die beiden Uhren verwechselt der Prüfer nicht:

```fuga finding=E-TYP-09@2
(defrecord Messung (zeit WallTime))
(defop alter [(m Messung)] -> Duration (- now m.zeit))
1
```

## Modell

```python
DAY = 86400 * 10**6       # the microseconds of a day


@dataclass(frozen=True, order=True)
class WallTime:
    """A point on the wall clock: whole microseconds since 1970-01-01, 0:00 UTC. An example shows it in UTC."""
    micros: int

    def __str__(self):
        return f'{Date(self.micros // DAY)}T{TimeOfDay(self.micros % DAY)}Z'


@dataclass(frozen=True, order=True)
class Date:
    """A day of the Gregorian calendar: how many days it lies after 1970-01-01."""
    days: int

    def __str__(self):
        year, month, day = civil(self.days)
        return f'{year:04d}-{month:02d}-{day:02d}'


@dataclass(frozen=True, order=True)
class TimeOfDay:
    """A time of day: whole microseconds since 0:00."""
    micros: int

    def __str__(self):
        hour, minute, second = parts_of_clock(self)
        rest = f'.{self.micros % 10**6:06d}'.rstrip('0').rstrip('.')
        return f'{hour:02d}:{minute:02d}:{second:02d}{rest}'


def days_of(year, month, day):
    """The days from 1970-01-01 to this day: 365 for each year, one more for each leap year."""
    y, m = (year - 1, month + 9) if month < 3 else (year, month - 3)       # a year that begins in March ends with the leap day
    return 365 * y + y // 4 - y // 100 + y // 400 + (153 * m + 2) // 5 + day - 1 - 719468


def civil(days):
    """(year, month, day) of the day that lies so many days after 1970-01-01: 400 years have 146097 days, and each begins
    in March, as in days_of."""
    ages, day = divmod(days + 719468, 146097)
    y = (day - day // 1460 + day // 36524 - day // 146096) // 365
    day -= 365 * y + y // 4 - y // 100
    m = (5 * day + 2) // 153
    year, month = (400 * ages + y, m + 3) if m < 10 else (400 * ages + y + 1, m - 9)
    return year, month, day - (153 * m + 2) // 5 + 1


def parts_of_clock(clock):
    """(hour, minute, second) of a TimeOfDay."""
    seconds = clock.micros // 10**6
    return seconds // 3600, seconds // 60 % 60, seconds % 60


WALL_TIME, DATE, TIME_OF_DAY = Con('WallTime'), Con('Date'), Con('TimeOfDay')
CALENDAR = {'WallTime': WallTime, 'Date': Date, 'TimeOfDay': TimeOfDay}
LIBRARY_TYPES.update({'WallTime': WALL_TIME, 'Date': DATE, 'TimeOfDay': TIME_OF_DAY})
HOLDS.update({name: lambda value, args, holds, kind=kind: isinstance(value, kind) for name, kind in CALENDAR.items()})
```
