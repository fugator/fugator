---
type: rule
id: MATH-22
title: "`atan2` im Ursprung"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-22 `atan2` im Ursprung

> `(atan2 y x)` ist 0.0, wenn `y` und `x` beide gleich 0.0 sind.

Satz N17 zu P5 und P19 ([[ADR-0107]]). Im Ursprung hat die Funktion keinen reellen Wert, und keine Antwort auf [[NR-77]] sagt, was herauskommt. Eine Null mit Vorzeichen zählt wie die ohne ([[NUM-17]]): Auch `(vec2 -0.0 0.0)`, das nach [[LIB-35]] gleich `(vec2 0.0 0.0)` ist, gibt 0.0; nach IEEE 754 gäbe `(atan2 0.0 -0.0)` π.

```fuga clean value=0.0
(atan2 0.0 0.0)
```

```fuga clean value=0.0
(atan2 0.0 -0.0)
```

```fuga clean value=0.0
(angle-of (vec2 -0.0 0.0))
```

## Modell

```python
def at_origin(y, x):
    return 0.0 if y == 0.0 and x == 0.0 else None
```
