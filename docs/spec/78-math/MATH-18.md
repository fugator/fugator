---
type: rule
id: MATH-18
title: "`pow` von 0 mit negativem Exponenten"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Unendlich rechnet das Modell nicht; es hält am Kasten `non-finite` in [[20-expressions]] an."
---
# MATH-18 `pow` von 0 mit negativem Exponenten

> `(pow x y)` ist Unendlich, wenn `x` gleich 0.0 und `y` kleiner als 0.0 ist.

Satz N50 zu P19 ([[ADR-0107]]). Eine Null mit Vorzeichen zählt wie die ohne ([[NUM-17]]); darin weicht der Satz von IEEE 754 ab, das für −0.0 und einen ungeraden ganzen Exponenten minus Unendlich gibt.

```fuga clean open=non-finite
(pow 0.0 -1.0)
```

```fuga clean open=non-finite
(pow -0.0 -3.0)
```

Mit einem positiven Exponenten hat die Funktion einen Wert:

```fuga clean open=NR-77
(pow 0.0 2.0)
```

## Modell

```python
def zero_to_negative(node, x, y):
    if x == 0.0 and y < 0.0:
        no_real_number('pow', node, 'Unendlich')
```
