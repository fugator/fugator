---
type: rule
id: DATA-12
title: "`get`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-12 `get`

> `(get m k)` ist `(Some v)` mit dem Wert `v`, den die Map `m` zu `k` hält, und `(None)`, wenn sie keinen hält.

Satz N33 zu P9 ([[ADR-0112]]), nach der entschiedenen Zeile „Suche … `Option`“.

```fuga clean value=2
(match (get {"a" 1 "b" 2} "b") ((Some v) v) ((None) 0))
```

```fuga clean value=true
(is-none (get {"a" 1} "c"))
```

```fuga finding=E-TYP-09@1
(or-else (get {"a" 1} 1) 0)
```

Eine Liste ist keine Map; ihren Platz liest `at` ([[DATA-26]]):

```fuga finding=E-TYP-09@1
(or-else (get [1 2] 0) 0)
```

## Modell

```python
data_signature('get', [map_of(K_T, V_T), K_T], option(V_T))


@form('get')
def eval_get(node, env, run):
    m, wanted = data_values('get', node, env, run)
    return some_or_none([v for k, v in m.entries if k == as_key(wanted, [k], node)])
```
