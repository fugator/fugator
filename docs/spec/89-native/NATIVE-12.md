---
type: rule
id: NATIVE-12
title: "Die Zeit im Text"
status: decided
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-12 Die Zeit im Text

> Ohne `:max` ist t in `(delay x t)` eine Zahl im Text, mindestens 0; anderes meldet der Prüfer mit `E-FORM-03`.

Satz N12, die Antwort A auf Karte 2 ([[ADR-0131]]). Wie viele Werte `delay` aufhebt, muss im Text stehen: entweder durch die Zeit selbst oder durch `:max` ([[NATIVE-14]]). So steht auch die Tiefe an `history` im Text ([[STATE-31]]).

```fuga clean value=1.0,1.0
(delay 1.0 3)
```

```fuga clean value=1,2,3
(let [t (+ (prev t 0) 1)]
  (delay t -0.0))
```

```fuga finding=E-FORM-03@1
(delay 1 -1.0)
```

```fuga finding=E-FORM-03@2
(let [z 0.05]
  (delay 1 z))
```

```fuga finding=E-FORM-03@2
(let [z 0.05]
  (delay 1 (* 2.0 z)))
```

Ein Operator mit einem Parameter für die Zeit geht damit nur mit `:max`:

```fuga finding=E-FORM-03@2
(defop echo [(x Float) (s Float)] -> Float
  (delay x s))
(echo 1.0 0.5)
```

```fuga clean value=1.0,1.0
(defop echo [(x Float) (s Float)] -> Float
  (delay x s :max 2.0))
(echo 1.0 0.5)
```

## Modell

```python
def delay_calls(facts):
    """(call, its time, the number behind its :max, None without one) of each call of delay that has its two arguments."""
    for node in delays(facts):
        args, options = call_parts(node) or ((), {})
        if len(args) == 2:
            yield node, args[1], options.get(':max')


def side_of_zero(number):
    """A number over 0, 0 or below 0, as the number this literal writes is, before it is rounded to a Float."""
    num, den, negative = exact(number.text)
    return -num if negative else num


IN_TEXT['delay'] = lambda node: {':max': 'Float'} | ({} if ':max' in map(text_of, node.items) else {2: 'Float'})      # t or :max, whichever says how much it keeps


@rule('NATIVE-12')
def delay_in_text(facts):
    for node, t, most in delay_calls(facts):
        if most is None and not (is_blank(t) or is_number(t) and side_of_zero(t) >= 0):
            yield Finding('E-FORM-03', node.line, f'ohne :max ist die Zeit von delay eine Zahl im Text, mindestens 0, nicht {text_of(t)}')
```
