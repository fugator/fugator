---
type: rule
id: MATH-10
title: "`asin`, `acos` und `atan`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-10 `asin`, `acos` und `atan`

> `(asin x)`, `(acos x)` und `(atan x)` sind der Winkel im Bogenmaß, dessen Sinus, Kosinus und Tangens die `Float` `x` ist, bei `asin` und `atan` von −π/2 bis π/2, bei `acos` von 0 bis π.

Satz N9 zu Karte 1 und W1 ([[ADR-0107]]), mit der Antwort A der Karte 1. Der Bereich ist der des genauen Werts; gerundet kann das Ergebnis eine Stelle darüber liegen, wie `pi` über π ([[MATH-07]]). Das Bit sagt [[NUM-20]].

```fuga clean value=0.5235987901687622
(asin 0.5)
```

```fuga clean value=0.0
(acos 1.0)
```

```fuga clean value=2.094395160675049
(acos -0.5)
```

`atan` nimmt jede Zahl:

```fuga clean value=1.5697963237762451
(atan 1000.0)
```

```fuga clean value=-0.7853981852531433
(atan -1.0)
```

```fuga finding=E-TYP-09@1
(atan (floor-int 2.5))
```

Außerhalb von −1 bis 1 geben `asin` und `acos` NaN ([[MATH-15]]):

```fuga clean value=NaN
(acos 2.0)
```

## Modell

```python
import math

for head in ('asin', 'acos', 'atan'):
    fixed_name(head, (FLOAT,), FLOAT)


@form('asin')
@form('acos')
@form('atan')
def eval_inverse(node, env, run):
    head = node.items[0].text
    args = library_values(node, env, run)
    known = first_known(nan_outside(head, args), beyond(head, args))
    if known is not None:
        return known
    (x,) = args

    def value(one):
        a = fixed(x, one)
        if head == 'atan':
            return angle(abs(a), one, one)
        b = math.isqrt(one * one - a * a)
        return angle(abs(a), b, one) if head == 'asin' else angle(b, a, one)
    exact = exactly_rounded(value)
    return exact if head == 'acos' else sign_of(x) * exact
```
