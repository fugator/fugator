---
type: rule
id: MATH-16
title: "`atan2` auf der negativen x-Achse"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-16 `atan2` auf der negativen x-Achse

> `(atan2 y x)` ist `pi`, wenn `y` gleich 0.0 und `x` kleiner als 0.0 ist.

Satz N48 zu P19 ([[ADR-0107]]). Auf der negativen x-Achse ist der Winkel π ([[MATH-11]]). Der Satz legt fest, was dort herauskommt, wenn die Null ein Vorzeichen trägt: Sie zählt wie die ohne, wie `=` es sagt ([[NUM-17]]). Darin weicht er von IEEE 754 ab, das für −0.0 −π gibt.

```fuga clean value=3.1415927410125732
(atan2 0.0 -1.0)
```

```fuga clean value=true
(= (atan2 -0.0 -2.5) pi)
```

Abseits der Achse gilt der genaue Winkel ([[NUM-20]]):

```fuga clean value=2.677945137023926
(atan2 0.5 -1.0)
```

```fuga clean value=3.1415927410125732
(atan2 -0.0 -1.0)
```

```fuga clean value=3.1415927410125732
(atan2 -0.0 (/ -1.0 0.0))
```

## Modell

```python
def on_negative_axis(y, x):
    return PI if y == 0.0 and x < 0.0 else None
```
