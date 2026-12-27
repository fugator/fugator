---
type: rule
id: TIME-07
title: "Zeiten laufen um"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-07 Zeiten laufen um

> Verlässt eine Rechnung mit Zeiten den Bereich ihres Typs, läuft sie um wie eine Grundrechenart mit `Int` ([[NUM-03]]).

Satz N64 zu P21 ([[ADR-0088]]). 64 Bit reichen für Dauern bis gut 420 Tage. Was die Runtime selbst zählt, läuft nicht um ([[TIME-49]]):

```fuga clean value=true
(< (+ (seconds 20000000.0) (seconds 20000000.0)) (seconds 0.0))
```

```fuga clean value=-32620402.0
(seconds (+ (seconds 20000000.0) (seconds 20000000.0)))
```

Im Modell, an den Grenzen der beiden Breiten ([[TIME-02]]):

```pycon
>>> time_value('+', ShowTime(2**127 - 1), Duration(1)).units == -2**127
True
>>> time_value('+', Duration(2**63 - 1), Duration(1)).units == -2**63
True
>>> negated(Duration(-2**63)).units == -2**63
True
```

## Modell

```python
# what TIME-07 says, bits does (TIME-02) wherever a computation with times gives a ShowTime or a Duration
```
