---
type: rule
id: MATH-26
title: "`not=`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-26 `not=`

> `(not= a b)` ist `(not (= a b))`.

Satz N21 zu P8 ([[ADR-0107]]), mit allem, was `=` vergleicht ([[NUM-17]], [[LIB-35]], [[IFACE-01]]): Es nimmt zwei Werte eines Typs, der `=` hat.

```fuga clean value=true
(not= 1 2)
```

```fuga clean value=false
(not= (vec2 1.0 2.0) (vec2 1.0 2.0))
```

```fuga clean value=false
(not= -0.0 0.0)
```

```fuga clean value=true
(not= :a :b)
```

Ein Literal wie `1` nimmt den Typ, den die andere Seite hat ([[TYPE-02]]); ein `Int` neben einer `Float` ist ein Fehler, wie bei `=`:

```fuga clean value=false
(not= 1 1.0)
```

```fuga finding=E-TYP-09@1
(not= (floor-int 1.0) 1.0)
```

```fuga finding=E-AUFRUF-01@1
(not= 1)
```

```fuga finding=E-AUFRUF-01@1
(not= 1 2 3)
```

Was kein `=` hat, hat auch kein `not=`:

```fuga finding=E-FUNKTION-04@2
(let [f (fn [x] (sin x))]
  (not= f f))
```

## Modell

```python
ALWAYS['not='] = BOOL


@typer('not=')
def type_not_equal(node, t):
    return library_typed('not=', node, t, 2, 2, lambda args: unequal_type(args, node, t))


def unequal_type(args, node, t):
    both = alike(args, node, t)
    if both is not None:
        equality(both, node, t)
    return BOOL


@form('not=')
def eval_not_equal(node, env, run):
    return not is_equal(*library_values('not=', node, env, run))
```
