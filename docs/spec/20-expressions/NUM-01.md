---
type: rule
id: NUM-01
title: "Int in 32 Bit"
status: proposed
decisions:
  - "[[ADR-0017]]"
---
# NUM-01 `Int` in 32 Bit

> `Int` ist eine ganze Zahl mit Vorzeichen in 32 Bit, auf der CPU wie auf der GPU.

Der Bereich reicht von −2147483648 bis 2147483647. Was hineinpasst, rechnet das Modell genau, bis an beide Ränder:

```fuga clean value=2147483647
(+ 2147483646 1)
```

```fuga clean value=-2147483648
(- -2147483647 1)
```

Was den Bereich verlässt, sagen [[NUM-03]] für die Grundrechenarten und [[NUM-12]] für Literale.

## Modell

```python
INT_MIN, INT_MAX = -2**31, 2**31 - 1
```
