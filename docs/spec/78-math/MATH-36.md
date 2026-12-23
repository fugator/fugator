---
type: rule
id: MATH-36
title: "`noise3` teilt durch 1.5"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-36 `noise3` teilt durch 1.5

> `noise3` teilt das Ergebnis durch 1.5.

Satz N31 zu P11 ([[ADR-0107]]). Mit acht Richtungen (±1, ±1, ±1) liegt der Wert zwischen −1.5 und 1.5; geteilt reicht er wie `noise2` von −1 bis 1. In der Mitte der Zelle wiegt jede Ecke ein Achtel; die Ecken (0, 0, 1) und (1, 1, 0) geben je 1.5, die anderen sechs heben sich auf. Das macht 3 · 1/8 = 0.375, geteilt durch 1.5 also 0.25:

```fuga clean value=0.25
(noise3 (vec3 0.5 0.5 0.5))
```

```fuga clean value=0.3041858673095703
(noise3 (vec3 0.25 0.5 0.75))
```

## Modell

```python
def shrunk(r, n):
    return f_over(r, 1.5) if n == 3 else r
```
