---
type: rule
id: MATH-14
title: "`pow`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Der Prüfer prüft die Typen; im Lauf gibt das Modell die Werte aus [[MATH-17]], NaN nach [[MATH-15]], Unendlich nach [[MATH-18]], die Werte aus [[MATH-52]], sonst das genaue Ergebnis, gerundet ([[NUM-20]])."
---
# MATH-14 `pow`

> `(pow x y)` ist `x` hoch `y`, für zwei `Float`, als `Float`.

Satz N13 zu Karte 5 und W1 ([[ADR-0107]]), mit der Antwort A der Karte 5: „A: nur Float“. Der Exponent ist eine `Float` wie die Basis; ein Zahlliteral ohne Punkt ist dort eine ([[NUM-08]]), auch über einen Namen ([[TYPE-02]]). Das Bit sagt [[NUM-20]].

```fuga clean value=0.20249998569488525
(pow 0.45 2)
```

```fuga clean value=0.09112498909235
(let [n 3] (pow 0.45 n))
```

Ein `Int` als Exponent ist `E-TYP-09` ([[NUM-05]]), wie die Generation `n` in SZ-12; die Datei schreibt `(pow 0.45 (float n))`:

```fuga finding=E-TYP-09@1
(let [n (min 4 (floor-int 3.5))] (pow 0.45 n))
```

```fuga clean value=0.09112498909235
(let [n (min 4 (floor-int 3.5))] (pow 0.45 (float n)))
```

Mit einem ganzzahligen Exponenten nimmt `pow` auch eine negative Basis ([[MATH-15]]):

```fuga clean value=-512.0
(pow -8.0 3.0)
```

```fuga clean value=1.4142135381698608
(pow 2.0 0.5)
```

```fuga clean value=0.1111111119389534
(pow 3.0 -2.0)
```

```fuga clean value=3.2939677238464355
(pow 1.0000001192092896 10000000.0)
```

Auch mit einem gebrochenen Exponenten kann das genaue Ergebnis in der Mitte zwischen zwei `Float` liegen; dann gilt die gerade letzte Stelle ([[NUM-20]]). 66049 ist 257², und 257³ ist 16974593; ein Viertel von 66049 hat die Wurzel 128,5. Die Hälfte von 66049 hat keine kurze Wurzel:

```fuga clean value=16974592.0
(pow 66049.0 1.5)
```

```fuga clean value=2121824.0
(pow 16512.25 1.5)
```

```fuga clean value=6001425.0
(pow 33024.5 1.5)
```

Ebenso zwischen 0 und der kleinsten `Float`, 2⁻¹⁴⁹:

```fuga clean value=0.0
(pow 2.0 -150.0)
```

## Modell

Wo `short_power` ([[NUM-20]]) x hoch y als Bruch gibt, rundet das Modell den; sonst rechnet es e hoch y·ln x.

```python
import math

fixed_name('pow', (FLOAT, FLOAT), FLOAT)


@form('pow')
def eval_pow(node, env, run):
    args = library_values(node, env, run)
    known = first_known(to_the_zero(*args), nan_outside('pow', args), zero_to_negative(*args), beyond('pow', args))
    if known is not None:
        return known
    x, y = args
    sign = sign_of(x) if y % 2.0 == 1.0 else 1.0
    if x == 0.0:
        return sign * 0.0
    short = short_power(abs(x), y)
    if short is not None:
        return sign * rounded(*short, False)
    return sign * exactly_rounded(lambda one: e_to(fixed(y, one) * ln_at(fixed(abs(x), one), one) // one, one))
```
