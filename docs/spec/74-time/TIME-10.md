---
type: rule
id: TIME-10
title: "`seconds` einer Zeit"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-10 `seconds` einer Zeit

> `(seconds t)` einer `Duration` oder `ShowTime` ist die Zahl ihrer Sekunden als `Float`, aus dem genauen Bruch einmal gerundet zur nächsten Zahl und bei Gleichstand zu der mit gerader letzter Stelle.

Satz N67, die Antwort A auf Karte 1 ([[ADR-0088]]). Welche Richtung gilt, sagt der Typ des Arguments. Weil die Zeit genau ist und nur das Ergebnis rundet, ist `(seconds tick-dt)` bei 120 Ticks je Sekunde in jedem Tick dieselbe Zahl.

```fuga clean value=0.5
(seconds (seconds 0.5))
```

```fuga clean value=2.0
(seconds (seconds 2))
```

## Modell

```python
def in_seconds(time):
    """Its seconds as a Float: from the exact fraction, rounded once (NUM-10)."""
    return rounded(abs(time.units), SECOND, time.units < 0, f'seconds mit {time}')
```
