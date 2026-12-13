---
type: rule
id: NUM-13
title: "Teilen zur Null hin"
status: proposed
decisions:
  - "[[ADR-0020]]"
---
# NUM-13 Teilen zur Null hin

> Geht eine Division mit zwei `Int` nicht auf, wird ihr genaues Ergebnis zur Null hin auf eine ganze Zahl gerundet.

Zur Null hin heißt: Was nach dem Komma käme, fällt weg, bei positiven wie bei negativen Ergebnissen. So teilen WGSL, C und Rust.

```fuga clean value=3
(/ 7 2)
```

```fuga clean value=-3
(/ -7 2)
```

```fuga clean value=-3
(/ 7 -2)
```

```fuga clean value=3
(/ -7 -2)
```

```fuga clean value=1
(/ -1 -1)
```

Liegt das genaue Ergebnis zwischen −1 und 1, ist es 0:

```fuga clean value=0
(/ -1 2)
```

Geht die Division auf, gibt es nichts zu runden:

```fuga clean value=-2
(/ 6 -3)
```

## Modell

```python
def toward_zero(a, b):
    """The exact quotient of two Int, rounded toward zero: its size rounded down, positive when the signs agree."""
    size = abs(a) // abs(b)
    return size if a * b > 0 else -size
```
