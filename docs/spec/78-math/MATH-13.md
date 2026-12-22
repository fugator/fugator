---
type: rule
id: MATH-13
title: "`log`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Der Prüfer prüft den Typ; im Lauf gibt das Modell unter 0 NaN ([[MATH-15]]), bei 0 minus Unendlich ([[MATH-19]]) und hält sonst an [[NR-77]] an."
---
# MATH-13 `log`

> `(log x)` ist der natürliche Logarithmus der `Float` `x`, als `Float`.

Satz N12 zu W1 ([[ADR-0107]]). Unter der Antwort 1 von [[NR-77]] wäre `(log 1.0)` 0.0.

```fuga clean open=NR-77
(log 1.0)
```

```fuga clean open=NR-77
(log 2)
```

```fuga clean open=non-finite
(log -1.0)
```

```fuga finding=E-TYP-09@1
(log true)
```

## Modell

```python
TYPERS['log'] = lambda node, t: floats('log', node, t, 1)


@form('log')
def eval_log(node, env, run):
    args = library_values('log', node, env, run)
    nan_outside('log', node, args)
    log_of_zero(node, *args)
    bits_open('log', node, *args)
```
