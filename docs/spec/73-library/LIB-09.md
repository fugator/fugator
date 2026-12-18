---
type: rule
id: LIB-09
title: "Negation und Betrag am Rand"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-09 Negation und Betrag am Rand

> Die Negation und der Betrag des `Int` −2147483648 sind −2147483648.

Satz N9 zu P2 ([[ADR-0088]]): Sie laufen um wie eine Grundrechenart mit `Int` ([[NUM-03]]); so rechnet auch WGSL mit `i32`.

```fuga clean value=-2147483648
(- -2147483648)
```

```fuga clean value=-2147483648
(abs -2147483648)
```

## Modell

```python
def negated_int(n):
    """The negation of an Int, which runs around as + and - do (NUM-03): -2147483648 stays -2147483648."""
    return wrap(-n)
```
