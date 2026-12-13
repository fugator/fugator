---
type: rule
id: READ-07
title: "Bool"
status: proposed
decisions:
  - "[[ADR-0030]]"
---
# READ-07 Bool

> `true` und `false` sind die beiden Werte von `Bool`.

```pycon
>>> [is_bool(Atom(t, 1)) for t in ('true', 'false', 'True', '1', ':true', '"true"')]
[True, True, False, False, False, False]
```

```fuga clean value=true
true
```

Ein Wert ist kein Name, ein `let` bindet ihn nicht ([[LET-01]]):

```fuga finding=E-FORM-03@1
(let [true 1]
  2)
```

## Modell

```python
def is_bool(node):
    return isinstance(node, Atom) and node.text in ('true', 'false')
```
