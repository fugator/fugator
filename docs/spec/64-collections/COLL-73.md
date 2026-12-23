---
type: rule
id: COLL-73
title: "Was ein Pool auf der CPU trägt"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0111]]"
---
# COLL-73 Was ein Pool auf der CPU trägt

> Ein Pool auf der CPU trägt jeden Typ fester Größe: die Texel-Typen, `Id`, `StrokeId`, `Unit`, `Duration`, `ShowTime` und jedes Enum und jeden Record, dessen Teile alle solche Typen sind; jeder andere Typ ist dort `E-TYP-09`.

TODO

## Modell

```python
POOLED_TYPES.extend([ID, UNIT_TYPE, *(Con(name) for name in ('StrokeId', 'Duration', 'ShowTime'))])
```
