---
type: rule
id: DATA-34
title: "`contains?`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-34 `contains?`

> `(contains? xs x)` ist wahr, wenn ein Element der Liste `xs` gleich `x` ist, und sonst falsch.

Satz N84 zu P20 ([[ADR-0112]]).

```fuga clean value=true
(contains? [1 2 3] 2)
```

```fuga clean value=false
(contains? (list Int) 2)
```

Eine Zahl ohne Punkt neben `Float` ist eine `Float` ([[NUM-08]]):

```fuga clean value=true
(contains? [1.0 2.0] 2)
```

```fuga finding=E-TYP-09@1
(contains? ["foyer"] 1)
```

Eine Map fragt man mit `get`; ob Schlüssel oder Werte gemeint sind, sähe man sonst nicht ([[DATA-16]]):

```fuga finding=E-TYP-07@1
(contains? {"a" 1} "a")
```

## Modell

```python
data_signature('contains?', [LIST_T, T], BOOL, [('Eq', 't')])


@form('contains?')
def eval_contains(node, env, run):
    xs, x = library_values('contains?', node, env, run)
    return any(is_equal(y, x) for y in elements(xs, node))
```
