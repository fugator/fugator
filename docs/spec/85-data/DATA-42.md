---
type: rule
id: DATA-42
title: "`remove`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-42 `remove`

> `(remove m k)` ist die Map `m` ohne den Eintrag zum Schlüssel `k` und `m` selbst, wenn sie keinen hat.

Satz N95 aus Nachtrag 5, zu P22 ([[ADR-0112]]).

```fuga clean value=["blau"]
(keys (remove {"rot" 3 "blau" 2} "rot"))
```

Einen Schlüssel, den es nicht gibt, zu entfernen, ist kein Versehen; die Runtime warnt nicht:

```fuga clean value=true
(= (remove {"rot" 3} "gelb") {"rot" 3})
```

```fuga clean value=0
(count (entries (remove {"rot" 3} "rot")))
```

Ein Schlüssel, der entfernt war, ist neu und kommt ans Ende ([[DATA-41]]):

```fuga clean value=["blau"|"rot"]
(keys (put (remove {"rot" 3 "blau" 2} "rot") "rot" 5))
```

```fuga finding=E-TYP-09@1
(count (entries (remove {"a" 1} 1)))
```

```fuga finding=E-TYP-09@1
(count (remove [1 2] 0))
```

## Modell

```python
data_signature('remove', [map_of(K_T, V_T), K_T], map_of(K_T, V_T))


@form('remove')
def eval_remove(node, env, run):
    m, unwanted = data_values('remove', node, env, run)
    return MapValue(tuple((k, v) for k, v in m.entries if k != as_key(unwanted, [k], node)))
```
