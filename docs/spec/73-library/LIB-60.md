---
type: rule
id: LIB-60
title: "floor, ceil und round an NaN und Unendlich"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# LIB-60 floor, ceil und round an NaN und Unendlich

> `floor`, `ceil` und `round` geben ein Argument, das nicht endlich ist, unverändert zurück.

Satz N25 zu P3 ([[ADR-0162]]), wie IEEE 754 es für das Runden zu einer ganzen Zahl nennt. Eine ganze Zahl am nächsten hat Unendlich nicht:

```fuga clean value=[NaN|inf|-inf]
[(floor (/ 0.0 0.0)) (ceil (/ 1.0 0.0)) (round (/ -1.0 0.0))]
```

Für `fract` sagt die Formel aus [[LIB-23]], was herauskommt, denn Unendlich minus Unendlich ist NaN ([[NUM-22]]):

```fuga clean value=[NaN|NaN]
[(fract (/ 1.0 0.0)) (fract (/ 0.0 0.0))]
```

## Modell

```python
def made_whole(to, x):
    """The Float x made whole by to, a Float; what is not finite stays as it is."""
    return zero_with_sign(float(to(x)), x) if math.isfinite(x) else x
```
