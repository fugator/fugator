---
type: rule
id: MATH-52
title: "Argumente, die nicht endlich sind"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# MATH-52 Argumente, die nicht endlich sind

> `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `log` und `pow` geben für ein Argument, das nicht endlich ist, was IEEE 754-2019 in Abschnitt 9.2.1 dafür nennt, außer wo eine andere Regel es sagt.

Satz N24 zu P3 ([[ADR-0162]]). Damit niemand die Norm braucht, steht hier, was sie nennt; wo in der Tabelle Vorzeichen fehlen, gilt der Satz über ihr.

| Aufruf | Ergebnis |
| --- | --- |
| jede der zehn mit einem NaN | NaN, außer `(pow x 0.0)` ([[MATH-17]]) und `(pow 1.0 y)`: 1.0 |
| `sin`, `cos`, `tan`, `asin`, `acos` von Unendlich oder minus Unendlich | NaN |
| `(atan inf)` | π/2; `(atan -inf)` ist −π/2 |
| `(exp inf)`, `(exp -inf)`, `(log inf)` | `inf`, 0.0, `inf`; `(log -inf)` ist NaN ([[MATH-15]]) |
| `(atan2 y inf)`, `(atan2 y -inf)`, `y` endlich | 0.0 und π mit dem Vorzeichen von `y`; mit `y` gleich 0 sagt es für minus Unendlich [[MATH-16]] |
| `(atan2 inf x)`, `x` endlich; `(atan2 inf inf)`; `(atan2 inf -inf)` | π/2; π/4; 3π/4; mit `-inf` als `y` negativ |
| `(pow x inf)`, der Betrag von `x` unter 1, gleich 1, über 1 | 0.0, 1.0, `inf`; mit `-inf` als Exponent `inf`, 1.0, 0.0 |
| `(pow inf y)`, `y` über 0, unter 0 | `inf`, 0.0 |
| `(pow -inf y)`, `y` eine ungerade ganze Zahl über 0, unter 0; eine gerade | `-inf`, −0.0; `inf`, 0.0 |
| `(pow -inf y)`, `y` keine ganze Zahl | NaN ([[MATH-15]]) |

Unendlich ist keine Zahl mit einem Bruchteil: Mit Unendlich als Exponent zählt [[MATH-15]] nicht.

```fuga clean value=[NaN|NaN|NaN|NaN|NaN|NaN]
(let [u (/ 1.0 0.0)] [(sin u) (cos (- u)) (tan u) (asin u) (acos (- u)) (log (- u))])
```

```fuga clean value=[NaN|NaN|NaN|NaN|NaN|NaN|NaN|NaN]
(let [n (/ 0.0 0.0)] [(sin n) (acos n) (atan n) (exp n) (log n) (atan2 n 1.0) (atan2 1.0 n) (pow n 2.0)])
```

```fuga clean value=[1.0|1.0|1.0|NaN]
(let [n (/ 0.0 0.0) u (/ 1.0 0.0)] [(pow n 0.0) (pow 1.0 n) (pow 1.0 u) (pow -1.0 n)])
```

```fuga clean value=[1.5707963705062866|-1.5707963705062866|inf|0.0|inf]
(let [u (/ 1.0 0.0)] [(atan u) (atan (- u)) (exp u) (exp (- u)) (log u)])
```

```fuga clean value=[0.0|-0.0|3.1415927410125732|-3.1415927410125732|3.1415927410125732]
(let [u (/ 1.0 0.0)] [(atan2 2.0 u) (atan2 -2.0 u) (atan2 2.0 (- u)) (atan2 -2.0 (- u)) (atan2 -0.0 (- u))])
```

```fuga clean value=[1.5707963705062866|-1.5707963705062866|0.7853981852531433|2.356194496154785|-2.356194496154785]
(let [u (/ 1.0 0.0)] [(atan2 u -2.0) (atan2 (- u) 2.0) (atan2 u u) (atan2 u (- u)) (atan2 (- u) (- u))])
```

```fuga clean value=[0.0|1.0|inf|inf|1.0|0.0]
(let [u (/ 1.0 0.0)] [(pow -0.5 u) (pow -1.0 u) (pow -2.0 u) (pow 0.5 (- u)) (pow -1.0 (- u)) (pow 2.0 (- u))])
```

```fuga clean value=[inf|0.0|-inf|-0.0|inf|0.0|NaN]
(let [u (/ 1.0 0.0)] [(pow u 0.5) (pow u -0.5) (pow (- u) 3.0) (pow (- u) -3.0) (pow (- u) 2.0) (pow (- u) -2.0) (pow (- u) 0.5)])
```

## Modell

```python
def beyond(head, args):
    """What IEEE 754-2019 names in 9.2.1 where an argument is not finite, behind the rules that name a value themselves;
    None where every argument is finite."""
    x, y = args[0], args[-1]
    if all(math.isfinite(a) for a in args):
        return None
    if head == 'pow' and x == 1.0:
        return 1.0
    if any(is_nan(a) for a in args):
        return math.nan
    if head == 'pow' and math.isinf(y):
        return 1.0 if abs(x) == 1.0 else math.inf if (abs(x) > 1.0) == (y > 0.0) else 0.0
    if head == 'pow':
        large = math.inf if y > 0.0 else 0.0
        return math.copysign(large, x) if y % 2.0 == 1.0 else large
    if head == 'atan2':                                  # (atan2 y x): the parts are named the other way round here
        eighths = 2 if math.isfinite(y) else 0 if y > 0.0 and math.isfinite(x) else 4 if math.isfinite(x) else 1 if y > 0.0 else 3
        return sign_of(x) * float_result(eighths * math.pi / 4)
    if head == 'atan':
        return sign_of(x) * float_result(math.pi / 2)
    return 0.0 if head == 'exp' and x < 0.0 else math.inf if head in ('exp', 'log') else math.nan
```
