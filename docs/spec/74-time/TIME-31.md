---
type: rule
id: TIME-31
title: "WallTime und Duration"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-31 WallTime und Duration

> Ein `WallTime` und eine `Duration` mit `+` oder `-` ergeben einen `WallTime`, auf die nächste Mikrosekunde gerundet; `(- d t)` ist `E-TYP-09`.

Satz N103 zu P3 ([[ADR-0133]]).

```fuga clean value=2026-12-22T18:48:21Z
(+ wall-clock (seconds 60.0))
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga clean value=2026-12-22T18:46:21Z
(- wall-clock (seconds 60.0))
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga finding=E-TYP-09@1
(- (seconds 60.0) wall-clock)
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

Von einer Dauer nach einem Zeitpunkt sagt der Satz nur `(- d t)`; `(+ d t)` ist ein `WallTime` und eine `Duration` mit `+` und damit einer, wie bei `ShowTime` ([[TIME-15]]):

```fuga clean value=2026-12-22T18:48:21Z
(+ (seconds 60.0) wall-clock)
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

Eine Mikrosekunde sind 254.016 Einheiten einer `Duration` ([[TIME-01]]). Gerundet wird zur nächsten, bei Gleichstand zur geraden, wie überall in der Bibliothek ([[NUM-10]]):

```pycon
>>> [later(WallTime(0), Duration(n)).micros for n in (127007, 127008, 127009, 3 * 127008, 5 * 127008, -127009)]
[0, 0, 1, 2, 2, -1]
```

Jenseits der 64 Bit, also in 292 000 Jahren, läuft er um wie `ShowTime` ([[TIME-07]]):

```pycon
>>> later(WallTime(2**63 - 1), Duration(254016)).micros == -2**63
True
```

## Modell

```python
def later(moment, span):
    """The WallTime a Duration after this one, rounded to a microsecond, at a tie to the even one."""
    return WallTime(bits(moment.micros + nearest_whole(span.units, MICRO), 64))


def nearest_whole(num, den):
    """The whole number nearest to num/den, at a tie the even one."""
    below, rest = divmod(num, den)
    return below + (2 * rest > den or 2 * rest == den and below % 2)
```
