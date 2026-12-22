---
type: rule
id: MATH-14
title: "`pow`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Der Prüfer prüft die Typen; im Lauf gibt das Modell die Werte aus [[MATH-17]], NaN nach [[MATH-15]], Unendlich nach [[MATH-18]] und hält sonst an [[NR-77]] an."
---
# MATH-14 `pow`

> `(pow x y)` ist `x` hoch `y`, für zwei `Float`, als `Float`.

Satz N13 zu Karte 5 und W1 ([[ADR-0107]]), mit der Antwort A der Karte 5: „A: nur Float“. Der Exponent ist eine `Float` wie die Basis; ein Zahlliteral ohne Punkt ist dort eine ([[NUM-08]]), auch über einen Namen ([[TYPE-02]]). Unter der Antwort 1 von [[NR-77]] wäre `(pow 0.45 2)` 0.20249999 und `(pow 0.45 3.0)` 0.091124989.

```fuga clean open=NR-77
(pow 0.45 2)
```

```fuga clean open=NR-77
(let [n 3] (pow 0.45 n))
```

Ein `Int` als Exponent ist `E-TYP-09` ([[NUM-05]]), wie die Generation `n` in SZ-12; die Datei schreibt `(pow 0.45 (float n))`:

```fuga finding=E-TYP-09@1
(let [n (min 4 (floor-int 3.5))] (pow 0.45 n))
```

```fuga clean open=NR-77
(let [n (min 4 (floor-int 3.5))] (pow 0.45 (float n)))
```

Mit einem ganzzahligen Exponenten nimmt `pow` auch eine negative Basis ([[MATH-15]]):

```fuga clean open=NR-77
(pow -8.0 3.0)
```

## Modell

```python
TYPERS['pow'] = lambda node, t: floats('pow', node, t, 2)


@form('pow')
def eval_pow(node, env, run):
    args = library_values('pow', node, env, run)
    if to_the_zero(*args) is not None:
        return to_the_zero(*args)
    nan_outside('pow', node, args)
    zero_to_negative(node, *args)
    bits_open('pow', node, *args)
```
