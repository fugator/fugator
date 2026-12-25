---
type: rule
id: MATH-19
title: "`log` von 0"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-19 `log` von 0

> `(log x)` ist minus Unendlich, wenn `x` gleich 0.0 ist.

Satz N51 zu P19 ([[ADR-0107]]); auch für −0.0, das gleich 0.0 ist ([[NUM-17]]).

```fuga clean value=-inf
(log 0.0)
```

```fuga clean value=-inf
(log -0.0)
```

## Modell

```python
import math


def log_of_zero(x):
    return -math.inf if x == 0.0 else None
```
