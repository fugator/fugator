---
type: rule
id: BYPASS-04
title: "`bypass` in der Kette"
status: decided
decisions:
  - "[[ADR-0132]]"
---
# BYPASS-04 `bypass` in der Kette

> `|>` setzt durch ein `bypass` hindurch ein: `(|> a (bypass c (f b)))` ist `(bypass c (f a b))`.

Satz S4 ([[ADR-0132]]), eine Ausnahme von [[DEFOP-32]] („Andere Formen stehen nicht in der Kette.“), wie [[DEFOP-31]] sie für `for-each` macht. So überbrückt man ein Glied, und die Kette bleibt, wie sie ist. Die 3.0 läuft an `(* 2.0)` vorbei und kommt in `(+ 1.0)` an:

```fuga clean value=4.0
(|> 3.0 (bypass true (* 2.0)) (+ 1.0))
```

```fuga clean value=7.0
(|> 3.0 (bypass false (* 2.0)) (+ 1.0))
```

Steht ein `for-each` darin, setzt die Kette dort ein, wo sie es ohne `bypass` täte:

```fuga clean value=[1|2]
(|> [1 2] (bypass true (for-each [x] (* x 2))))
```

Welche Sammlung durchläuft, sagt trotzdem der erste Binder ([[BYPASS-02]]), hier `[1 2]`, auch wenn die Kette in den zweiten einsetzt:

```fuga clean value=[1|2]
(|> [10 20] (bypass true (for-each [x [1 2] y] (+ x y))))
```

Auch durch zwei hindurch:

```fuga clean value=6.0
(|> 3.0 (bypass false (bypass false (* 2.0))))
```

Hat der Wert im `bypass` keinen Platz, ist die Kette falsch geschrieben ([[DEFOP-32]]):

```fuga finding=E-FORM-03@1
(|> 1 (bypass true (let [a 2])))
```

```fuga finding=E-FORM-03@1
(|> 1 (bypass true))
```

## Modell

```python
def into_bypass(e, value, is_form):
    """In a bypass, the value of the chain goes where it would go in what stands there."""
    rest = inserted(e.items[2], value, is_form) if len(e.items) == 3 else None
    return rest and Seq('(', e.items[:2] + (rest,), e.line, e.path)


INSERTING['bypass'] = into_bypass
```
