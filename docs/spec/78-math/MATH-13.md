---
type: rule
id: MATH-13
title: "`log`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Der Prüfer prüft den Typ; im Lauf gibt das Modell unter 0 NaN ([[MATH-15]]), bei 0 minus Unendlich ([[MATH-19]]), die Werte aus [[MATH-52]], sonst das genaue Ergebnis, gerundet ([[NUM-20]])."
---
# MATH-13 `log`

> `(log x)` ist der natürliche Logarithmus der `Float` `x`, als `Float`.

Satz N12 zu W1 ([[ADR-0107]]). Das Bit sagt [[NUM-20]].

```fuga clean value=0.0
(log 1.0)
```

```fuga clean value=0.6931471824645996
(log 2)
```

```fuga clean value=6.907755374908447
(log 1000.0)
```

```fuga clean value=NaN
(log -1.0)
```

```fuga finding=E-TYP-09@1
(log true)
```

## Modell

```python
fixed_name('log', (FLOAT,), FLOAT)


@form('log')
def eval_log(node, env, run):
    args = library_values(node, env, run)
    known = first_known(nan_outside('log', args), log_of_zero(*args), beyond('log', args))
    if known is not None:
        return known
    (x,) = args
    return exactly_rounded(lambda one: ln_at(fixed(x, one), one))
```
