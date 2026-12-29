---
type: chapter
title: "Zeit"
status: draft
date: 2026-12-17
needs:
  - "[[69-swap]]"
  - "[[73-library]]"
---
# Zeit

Das Kapitel bringt die Regeln des Pakets Bibliothek Teil 1 zur Zeit ([[ADR-0088]], Karte 1, P18 bis P23): die Typen `ShowTime` und `Duration`, die Werte `now` und `tick-dt`, wie Zeiten rechnen und vergleichen, `seconds` in beide Richtungen und `cycle`. Eine Zeit ist eine ganze Zahl von Einheiten der Show-Zeit ([[ISLAND-01]]); wo die Ticks einer Island liegen, sagt [[60-islands]]. Dazu kommen aus dem Paket Dateien, Filme und Uhrzeit ([[ADR-0133]]) Uhrzeit und Datum: `wall-clock`, die Typen `WallTime`, `Date` und `TimeOfDay`, und wie sie gelesen und geschrieben werden. `now` ist die Zeit für Bewegung und springt nie; `wall-clock` ist die Zeit des Kalenders und springt, auch zurück, wenn jemand den Rechner stellt.

```python
@dataclass(frozen=True, order=True)
class ShowTime:
    """A point of the show in units of 1/254016000000 second (ISLAND-01)."""
    units: int

    def __str__(self):
        return f'(ShowTime {self.units})'


@dataclass(frozen=True, order=True)
class Duration:
    """A span in the same units."""
    units: int

    def __str__(self):
        return f'(Duration {self.units})'


library_calls('seconds', 'cycle')
```

Beide zeigt das Modell in diesen Einheiten; ein Schritt der Anzeige ist 1/60 Sekunde:

```pycon
>>> [show_value(v) for v, effects in run_ticks(read('[now tick-dt]'), 2)]
['[(ShowTime 0)|(Duration 4233600000)]', '[(ShowTime 4233600000)|(Duration 4233600000)]']
```

Über einem Wert auf der GPU hält das Modell an `seconds` und `cycle` an wie an den Namen von [[73-library]]:

```fuga finding=E-TYP-09@1
(seconds (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

```fuga finding=E-TYP-09@1
(cycle (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) (seconds 2.0))
```

## Typen

![[TIME-01]]

![[TIME-02]]

## `now` und `tick-dt`

![[TIME-03]]

![[TIME-04]]

Den Wert von `now` in einem Tick ohne Nummer, wie ihn ein Treiber allein rechnet, kennt das Modell nicht (Kasten `time-values` in [[60-islands]]).

## Rechnen und vergleichen

![[TIME-05]]

![[TIME-15]]

![[TIME-16]]

![[TIME-06]]

![[TIME-07]]

![[TIME-08]]

## `seconds`

![[TIME-09]]

![[TIME-17]]

![[TIME-18]]

![[TIME-49]]

![[TIME-10]]

![[TIME-11]]

Ebenso wird die Zahl hinter `:max-dt` am Kopf einer Island zu einer Zeit ([[ISLAND-40]]):

```python
SPAN_OF.append(lambda x: duration_of_int(x) if is_int(x) else duration_of_float(x))
```

## `cycle`

![[TIME-12]]

![[TIME-19]]

![[TIME-20]]

![[TIME-13]]

![[TIME-14]]

![[NR-68]]

## Uhrzeit und Datum

Welche Zeit die Wanduhr zeigt und auf welche Zeitzone der Rechner gestellt ist, weiß das Modell nicht. Ein Beispiel stellt sie in seinem Drehbuch ([[72-sources]]) mit einer Zeile `;; @ k wall-clock t`, mit `t` in den Formen von [[TIME-41]], die einen Zeitpunkt nennen: Von Tick k von `show` an läuft die Uhr mit der Show weiter, und die Zone der Zeile ist die des Rechners, ohne Angabe UTC. Hinter `t` können nach Kommas weitere Zeitpunkte stehen, die Umstellungen der Zone, jeder mit seinem Versatz `Z` oder `±hh:mm`: Ab jedem Zeitpunkt der Zeile ist der Rechner UTC so weit voraus, wie er es nennt, und vor dem frühesten so weit wie dieser. Eine spätere Zeile stellt die Uhr neu, auch zurück, und nennt die Zone neu: Von den Umstellungen der früheren gilt keine mehr. Vor der ersten Zeile und ohne eine hält das Modell an:

> [!missing] wall-clock
> Was die Wanduhr des Rechners zeigt und auf welche Zeitzone er gestellt ist, bevor eine Zeile des Drehbuchs beides nennt.

```python
MICRO = SECOND // 10**6       # the units of the show time in a microsecond


@dataclass(frozen=True)
class Zone:
    """The time zone of a computer: from which microsecond since 1970-01-01, 0:00 UTC, on it is how many seconds ahead of
    UTC, in the order of time."""
    offsets: tuple

    def offset(self, micros):
        """How far it is ahead of UTC at this point, in microseconds."""
        return [seconds for start, seconds in self.offsets if start <= micros][-1] * 10**6


def fixed_zone(seconds):
    return Zone(((-math.inf, seconds),))


def wall_at(run, what):
    """(the WallTime the clock of the computer shows when the tick begins, the time zone it is set to), as the last line
    of the script before sets them."""
    turn = run.island
    now = turn.clock.begins(turn.k) if turn.k is not None else -math.inf
    lines = [line for line in turn.islands.walls if line[0] <= now] if turn.islands else []
    if not lines:
        not_modelled('wall-clock', what)
    start, moment, zone = lines[-1]
    return WallTime(moment.micros + (now - start) // MICRO), zone


def zone_of(run):
    return READ[0](wall_at(run, 'die Zeitzone des Rechners')[1], run)


def wall_line(text):
    """(WallTime, time zone) a line of the script sets the clock to, the changes of the zone behind commas; None where it
    writes none, a change without its distance from UTC, or two distances for one point."""
    utc = fixed_zone(0)
    (moment, zone), *changes = [(moment_written(point, utc), zone_behind(point, None)[1]) for point in map(str.strip, text.split(','))]
    if moment is None or any(None in change for change in changes):
        return None
    offsets = sorted({(at.micros, ahead.offsets[0][1]) for at, ahead in [(moment, zone or utc), *changes]})
    if len({start for start, _ in offsets}) < len(offsets):
        return None
    return moment, Zone(((-math.inf, offsets[0][1]), *offsets[1:]))


SCRIPT_WORDS['wall-clock'] = (wall_line, lambda islands, line: islands.walls.append((SHOW.time(line.k), *line.value)))
SWAPPED.append(lambda s, new: new.islands.walls.extend(s.islands.walls))        # the clock goes on over a swap
```

```fuga clean open=wall-clock
wall-clock
```

```fuga clean open=wall-clock ticks=2
wall-clock
;; @ 4 wall-clock 2026-12-22T18:47:21Z
```

Eine zweite Zeile stellt die Uhr, hier zurück; `show` hat zwei Ticks in einem von `main`:

```fuga clean value=18:00:00,17:00:00,17:00:00.016666
wall-clock.time
;; @ 0 wall-clock 2026-12-22T18:00:00Z
;; @ 2 wall-clock 2026-12-22T17:00:00Z
```

Mit den Umstellungen von Berlin gilt für einen Tag im Sommer die Sommerzeit, auch wenn die Uhr im Winter steht ([[TIME-33]]), 2:30 gibt es am 28.03.2027 nicht und am 31.10.2027 zweimal ([[TIME-34]]). Ohne sie gilt der Versatz der Zeile das ganze Jahr:

```fuga clean value=[2027-01-10T17:00:00Z|2027-04-01T16:00:00Z|2027-03-28T01:00:00Z|2027-10-31T00:30:00Z|2027-11-01T17:00:00Z]
[(wall-time 2027-01-10 18:00) (wall-time 2027-04-01 18:00) (wall-time 2027-03-28 02:30) (wall-time 2027-10-31 02:30) (wall-time 2027-11-01 18:00)]
;; @ 0 wall-clock 2026-12-24T18:29:50+01:00, 2027-03-28T03:00+02:00, 2027-10-31T02:00+01:00
```

```fuga clean value=2027-04-01T17:00:00Z
(wall-time 2027-04-01 18:00)
;; @ 0 wall-clock 2026-12-24T18:29:50+01:00
```

Kommt eine Umstellung, während die Show läuft, springt die Uhr:

```fuga clean value=01:59:59.99,03:00:00.006666
wall-clock.time
;; @ 0 wall-clock 2027-03-28T01:59:59.99+01:00, 2027-03-28T03:00+02:00
```

Eine spätere Zeile ohne Umstellungen lässt keine übrig, hier ab dem zweiten Tick von `main`:

```fuga clean value=2027-04-01T16:00:00Z,2027-04-01T17:00:00Z
(wall-time 2027-04-01 18:00)
;; @ 0 wall-clock 2026-12-24T18:29:50+01:00, 2027-03-28T03:00+02:00
;; @ 2 wall-clock 2026-12-24T18:30:50+01:00
```

Auch vergangene Umstellungen können dort stehen, in beliebiger Reihenfolge. Eine Zeile, die für denselben Zeitpunkt zwei Versätze nennt oder für eine Umstellung keinen, lehnt das Werkzeug ab:

```pycon
>>> moment, zone = wall_line('2026-07-01T12:00+02:00, 2026-10-25T02:00+01:00, 2026-03-29T03:00+02:00, 2025-10-26T02:00+01:00')
>>> str(moment), [str(WallTime(start)) for start, _ in zone.offsets[1:]], [seconds for _, seconds in zone.offsets]
('2026-07-01T10:00:00Z', ['2026-03-29T01:00:00Z', '2026-07-01T10:00:00Z', '2026-10-25T01:00:00Z'], [3600, 7200, 7200, 3600])
>>> [wall_line(s) is None for s in ('2026-07-01T12:00+02:00, 2026-07-01T10:00Z', '2026-07-01T12:00+02:00, 2026-07-01T12:00+02:00', '2026-07-01T12:00Z,', '2026-07-01T12:00Z, morgen', '2026-07-01T12:00, 2026-10-25T02:00', '2026-07-01T12:00, 1792890000', '2026-07-01T12:00, 2026-10-25T02:00Z')]
[True, False, True, True, True, True, False]
```

Über einen Swap läuft sie weiter:

```pycon
>>> s = begin(read('wall-clock.time'), {}, text='wall-clock.time\n;; @ 0 wall-clock 2026-12-22T18:00:00Z')
>>> def of_main(s):
...     return [show_value(v) for _ in range(4) for name, v, effects in next_instant(s.islands, s.cells, s.done) if name == 'main']
>>> of_main(s)
['18:00:00', '18:00:00.016666']
>>> of_main(SWAPS[0](s, read('[wall-clock.time wall-clock.time]'), False))[0]
'[18:00:00.033333|18:00:00.033333]'
```

### Typen

![[TIME-21]]

![[TIME-22]]

![[TIME-23]]

![[TIME-24]]

![[TIME-25]]

![[TIME-26]]

### Blätter

![[TIME-27]]

![[TIME-28]]

### Rechnen und vergleichen mit Uhrzeit und Datum

![[TIME-29]]

![[TIME-30]]

![[TIME-31]]

![[TIME-32]]

![[TIME-33]]

![[TIME-34]]

![[TIME-35]]

![[TIME-48]]

![[TIME-36]]

![[TIME-37]]

![[TIME-38]]

![[TIME-39]]

### Von außen und als Text

Der Host liest in Dateien und Nachrichten diese Formen ([[TIME-41]]):

| Typ | Formen als Text |
| --- | --- |
| `Date` | `jjjj-mm-tt`, `t.m.jjjj`, mit einer oder zwei Ziffern für `t` und `m` |
| `TimeOfDay` | `h:mm` oder `h:mm:ss`, mit einer oder zwei Ziffern für `h` |
| `WallTime` | ein `Date`, dann `T` oder ein Leerzeichen, dann eine `TimeOfDay`, auch mit einem Bruchteil der Sekunde (`19:47:21.123`), dann `Z`, `+hh:mm`, `-hh:mm` oder nichts für die Zone des Rechners; oder eine Zahl nach [[TIME-40]] |

![[TIME-40]]

![[TIME-41]]

![[TIME-42]]

![[TIME-43]]

In einem Muster stehen diese Buchstaben ([[TIME-44]]):

| Muster | steht für | an |
| --- | --- | --- |
| `yyyy`, `MM`, `M`, `dd`, `d` | Jahr, Monat und Tag, mit oder ohne führende Null | `WallTime`, `Date` |
| `EEEE`, `MMMM` | Wochentag und Monat als Wort | `WallTime`, `Date` |
| `HH`, `H`, `mm`, `ss` | Stunde von 0 bis 23, Minute, Sekunde | `WallTime`, `TimeOfDay` |

![[TIME-44]]

![[TIME-45]]

![[TIME-46]]

![[TIME-47]]
