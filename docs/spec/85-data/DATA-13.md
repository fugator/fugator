---
type: rule
id: DATA-13
title: "`entries`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-13 `entries`

> `(entries m)` ist die Liste der Einträge der Map `m`, jeder ein Paar aus Schlüssel und Wert.

Satz N34 zu P9 und W1 ([[ADR-0112]]): Über eine Map geht man über ihre Einträge.

```fuga clean value=[1|2]
(for-each [[k v] (entries {"a" 1 "b" 2})] v)
```

```fuga clean value=2
(count (entries {"a" 1 "b" 2}))
```

```pycon
>>> show_value(run_program(read('(entries {"a" 1 "b" 2})'), 1)[0])
'[(pair "a" 1)|(pair "b" 2)]'
```

## Modell

```python
data_signature('entries', [map_of(K_T, V_T)], list_type(pair_of(K_T, V_T)))


@form('entries')
def eval_entries(node, env, run):
    (m,) = library_values('entries', node, env, run)
    return Items(PairValue(k, v) for k, v in m.entries)
```
