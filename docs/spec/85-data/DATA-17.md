---
type: rule
id: DATA-17
title: "`keys`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-17 `keys`

> `(keys m)` ist die Liste der Schlüssel der Map `m`, in der Folge von `(entries m)`.

Satz N87 zu P20 ([[ADR-0112]]).

```fuga clean value=["rot"|"blau"]
(keys {"rot" 3 "blau" 2})
```

Eine Liste ist keine Map:

```fuga finding=E-TYP-09@1
(count (keys [1 2]))
```

Ein Name, den das Programm selbst bindet, verdeckt den der Bibliothek ([[LET-08]]), wie das Keyboard `keys` in `18-klang`:

```fuga clean value=3
(let [keys 3] keys)
```

## Modell

```python
data_signature('keys', [map_of(K_T, V_T)], list_type(K_T))


@form('keys')
def eval_keys(node, env, run):
    (m,) = library_values('keys', node, env, run)
    return Items(k for k, v in m.entries)
```
