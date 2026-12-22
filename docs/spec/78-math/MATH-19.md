---
type: rule
id: MATH-19
title: "`log` von 0"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Unendlich rechnet das Modell nicht; es hält am Kasten `non-finite` in [[20-expressions]] an."
---
# MATH-19 `log` von 0

> `(log x)` ist minus Unendlich, wenn `x` gleich 0.0 ist.

Satz N51 zu P19 ([[ADR-0107]]); auch für −0.0, das gleich 0.0 ist ([[NUM-17]]).

```fuga clean open=non-finite
(log 0.0)
```

```fuga clean open=non-finite
(log -0.0)
```

## Modell

```python
def log_of_zero(node, x):
    if x == 0.0:
        no_real_number('log', node, 'minus Unendlich')
```
