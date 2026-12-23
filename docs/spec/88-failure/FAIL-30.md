---
type: rule
id: FAIL-30
title: "`oks`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-30 `oks`

> `(oks xs)` ist über einer Liste `xs` vom Typ `(List (Result T E))` die Liste der `v` aller `(Ok v)` in ihrer Folge, vom Typ `(List T)`.

## Modell

```python
R_T, E_T = Con('r'), Con('e')
data_signature('oks', [list_type(result_type(R_T, E_T))], list_type(R_T))
for names in (LOOPS, OVER_COLLECTION, MADE):
    names.append('oks')
LIBRARY_MODULES['core'].add('oks')
LIBRARY_NAMES.append('oks')


@form('oks')
def eval_oks(node, env, run):
    (xs,) = library_values(node, env, run)
    return tuple(x.payload[0] for x in xs if x.name == 'Ok')
```
