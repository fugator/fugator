---
type: rule
id: DEVICE-104
title: "Eine Zahl mit 32 Bit ist kein Zeitpunkt"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# DEVICE-104 Eine Zahl mit 32 Bit ist kein Zeitpunkt

> Ein Float mit 32 Bit passt an einen Eintrag vom Typ `WallTime` nicht.

Satz N113 zu P2 ([[ADR-0133]]). Eine solche Zahl trifft einen Zeitpunkt von heute nur auf etwa eine Minute genau. Der Eintrag behält seinen letzten Wert ([[DEVICE-12]], [[DEVICE-40]]). Eine ganze Zahl, ein Float mit 64 Bit und ein Text passen, wie [[TIME-40]] und [[TIME-41]] sie lesen; `Single` steht hier für einen Float mit 32 Bit, wie viele Sender ihn schicken:

```pycon
>>> wetter, = read('(OscIn w :port 9000 :out [(zeit (Events WallTime)) (temp Float :init 0.0)])')
>>> [[(port, str(v)) for port, v in delivered([wetter], '/zeit', [arg])] for arg in (1797965241, 1797965241.123, Single(1797965241.0))]
[[('zeit', '2026-12-22T18:47:21Z')], [('zeit', '2026-12-22T18:47:21.123Z')], []]
>>> [[str(v) for port, v in delivered([wetter], '/zeit', [arg])] for arg in ('2026-12-22T19:47:21+01:00', '22.12.2026 19:47', 'gestern', True, math.inf)]
[['2026-12-22T18:47:21Z'], ['2026-12-22T19:47:00Z'], [], [], []]
>>> delivered([wetter], '/temp', [Single(0.5)])
[('temp', 0.5)]
```

Einen Tag und eine Uhrzeit liest er nur aus Text; der Rechner dieser Funktionen steht auf UTC:

```pycon
>>> uhr, = read('(OscIn u :port 9000 :out [(tag Date :init 2026-01-01) (um TimeOfDay :init 18:00)])')
>>> [str(v) for address, arg in (('/tag', '24.12.2026'), ('/um', '8:30'), ('/tag', '8:30')) for p, v in delivered([uhr], address, [arg])]
['2026-12-24', '08:30:00']
>>> delivered([uhr], '/um', [1830]), delivered([uhr], '/tag', [20261224.0])
([], [])
>>> uhr, = read('(Serial u :device "COM3" :out [(seit (Events WallTime)) (um (Events TimeOfDay))])')
>>> [(p, str(v)) for p, v in line_delivered(uhr, '2026-12-22T19:47:21+01:00;19:47')]
[('seit', '2026-12-22T18:47:21Z'), ('um', '19:47:00')]
>>> line_delivered(uhr, 'morgen;19:47')
[]
```

## Modell

```python
class Single(float):
    """An argument that came as a number of 32 bits."""


def as_time(arg, name):
    """An argument or a word as a WallTime, a Date or a TimeOfDay (TIME-40, TIME-41); None where it does not fit. The
    computer is set to UTC."""
    if type(arg) is str:
        return moment_written(arg, fixed_zone(0)) if name == 'WallTime' else {'Date': any_day_written, 'TimeOfDay': any_time_written}[name](arg)
    if name != 'WallTime' or type(arg) not in (int, float) or not math.isfinite(arg):
        return None
    return moment_of_number(f'{arg:.6f}')
```
