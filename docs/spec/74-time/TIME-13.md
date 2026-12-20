---
type: rule
id: TIME-13
title: "`cycle` ohne Periode"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-13 `cycle` ohne Periode

> Ist `d` nicht größer als null, ist `(cycle t d)` 0.0.

Satz N70 zu P23 ([[ADR-0088]]), wie die Division durch null ([[NUM-15]]).

```fuga clean value=0.0
(cycle now (seconds 0.0))
```

## Modell

```python
def no_period():
    return 0.0
```
