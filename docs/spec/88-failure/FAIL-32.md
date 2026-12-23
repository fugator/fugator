---
type: rule
id: FAIL-32
title: "`and-then`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-32 `and-then`

> `(and-then r f)` ist für `(Ok v)` der Wert von `(f v)`, selbst ein `Result` mit demselben Fehlertyp, und für `(Err e)` wieder `(Err e)`; über einer `Option` ebenso mit `(Some x)` und `(None)`.

## Modell

```python
A, B = Con('a'), Con('b')
over_either('and-then', Signature('and-then', [option(A), fn_type([A], option(B))], {}, option(B), {'a': A, 'b': B}),
            Signature('and-then', [result_type(A, E_T), fn_type([A], result_type(B, E_T))], {}, result_type(B, E_T), {'a': A, 'b': B, 'e': E_T}))
LIBRARY_MODULES['core'].add('and-then')
LIBRARY_NAMES.append('and-then')


@form('and-then')
def eval_and_then(node, env, run):
    r, f = library_values(node, env, run)
    return call(f, [r.payload[0]], run, node) if r.name in ('Some', 'Ok') else r
```
