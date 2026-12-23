---
type: rule
id: TIME-40
title: "Eine Zahl als Zeitpunkt"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-40 Eine Zahl als Zeitpunkt

> Wo der Host einen `WallTime` liest, zählt eine Zahl ab 1970, 0 Uhr UTC, je nach ihrem Betrag in Sekunden (unter 10 hoch 11), Millisekunden (unter 10 hoch 14), Mikrosekunden (unter 10 hoch 17) oder Nanosekunden.

Satz N112 zu P2 ([[ADR-0133]]). Jede Stufe ist tausendmal die vorige; so gelesen reicht jede vom März 1973 bis ins Jahr 5138 (P2). Dieselbe Sekunde in vier Stufen, die ersten beiden mit und ohne Bruchteil:

```pycon
>>> [str(moment_of_number(x)) for x in ('1797965241', '1797965241.123', '1797965241123', '1797965241123000', '1797965241123000000')]
['2026-12-22T18:47:21Z', '2026-12-22T18:47:21.123Z', '2026-12-22T18:47:21.123Z', '2026-12-22T18:47:21.123Z', '2026-12-22T18:47:21.123Z']
```

Die Grenzen, und ein Zeitpunkt vor 1970:

```pycon
>>> [str(moment_of_number(x)) for x in ('99999999999', '100000000000', '99999999999999', '100000000000000', '99999999999999999', '100000000000000000', '-1797965241')]
['5138-11-16T09:46:39Z', '1973-03-03T09:46:40Z', '5138-11-16T09:46:39.999Z', '1973-03-03T09:46:40Z', '5138-11-16T09:46:39.999999Z', '1973-03-03T09:46:40Z', '1913-01-10T05:12:39Z']
```

Eine Zahl, bis zu der kein `WallTime` reicht, ist keiner:

```pycon
>>> [moment_of_number(x) is None for x in ('9223372036854775807000', '9223372036854775807499', '9223372036854775808000', '-9223372036854775808000', '-9223372036854775809000')]
[False, False, True, False, True]
```

## Modell

```python
def moment_of_number(text):
    """The WallTime a number means that counts from 1970-01-01, 0:00 UTC."""
    return moment_counted(*exact(text))


def moment_counted(num, den, negative):
    """The same of a fraction: what it counts shows its size. None where no WallTime reaches so far."""
    many, few = next(((many, 1) for below, many in ((10**11, 10**6), (10**14, 10**3), (10**17, 1)) if num < below * den), (1, 1000))
    micros = nearest_whole((-num if negative else num) * many, den * few)
    return WallTime(micros) if micros == bits(micros, 64) else None
```
