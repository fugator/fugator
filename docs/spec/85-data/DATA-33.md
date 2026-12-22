---
type: rule
id: DATA-33
title: "`is-none`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-33 `is-none`

> `(is-none o)` ist wahr, wenn die `Option` `o` `(None)` ist, und sonst falsch.

Satz N48 zu P15 ([[ADR-0112]]).

```fuga clean value=true
(is-none (first (list Int)))
```

```fuga clean value=false
(is-none (first [1]))
```

Es ist ein Operator und keine Umschreibung auf `(is o None)`; ein `Int` darin ist deshalb `E-TYP-09` und nicht `E-MUSTER-02` ([[LIB-56]]):

```fuga finding=E-TYP-09@1
(is-none 1)
```

## Modell

```python
data_signature('is-none', [option(T)], BOOL)


@form('is-none')
def eval_is_none(node, env, run):
    (o,) = library_values('is-none', node, env, run)
    return o.name == 'None'
```
