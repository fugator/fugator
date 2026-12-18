---
type: rule
id: LIB-19
title: "Der Betrag eines `Int`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-19 Der Betrag eines `Int`

> Der Betrag eines `Int` ist die Zahl, wenn sie nicht negativ ist, und sonst ihre Negation.

Satz N19 zu P6 ([[ADR-0088]]); am Rand gilt [[LIB-09]].

```fuga clean value=7
(abs -7)
```

```fuga clean value=7
(abs 7)
```

## Modell

```python
def magnitude_int(n):
    return max(n, negated_int(n))      # -2147483648 is its own negation (LIB-09)
```
