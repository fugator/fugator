---
type: rule
id: LIB-25
title: "Außerhalb des Bereichs die nähere Grenze"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-25 Außerhalb des Bereichs die nähere Grenze

> Wird eine `Float` zum `Int` oder zur `Duration` und liegt sie außerhalb ihres Bereichs, ist das Ergebnis die nähere Grenze.

Satz N25 zu P9 ([[ADR-0088]]), wie die Zeile der Tabelle in `ne-abschluss.md` 6.2 es in der Richtung entschieden hat; für eine `Duration` [[TIME-11]].

```fuga clean value=2147483647
(int 30000000000.0)
```

```fuga clean value=-2147483648
(floor-int -30000000000.0)
```

```fuga clean value=[2147483647|-2147483648]
[(int (/ 1.0 0.0)) (round-int (/ -1.0 0.0))]
```

## Modell

```python
def into_int(n):
    """An integer as an Int: outside its range the nearer bound."""
    return max(INT_MIN, min(INT_MAX, n))
```
