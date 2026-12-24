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

Satz S9b zu P9 ([[ADR-0125]]):

```fuga clean value=20
(match (and-then (catch (at! [1 2] 1)) (fn [x] (Ok (* x 10)))) ((Ok v) v) ((Err _) -1))
```

```fuga clean value="at!"
(match (and-then (catch (at! [1 2] 5)) (fn [x] (Ok (* x 10)))) ((Ok v) "ok") ((Err f) f.text))
```

```fuga clean value=6
(match (and-then (Some 3) (fn [x] (if (< x 5) (Some (* x 2)) (None)))) ((Some y) y) ((None) 0))
```

```fuga clean value=0
(match (and-then (Some 7) (fn [x] (if (< x 5) (Some (* x 2)) (None)))) ((Some y) y) ((None) 0))
```

```fuga clean value=0
(match (and-then (first (list Int)) (fn [x] (Some x))) ((Some y) y) ((None) 0))
```

`f` gibt dieselbe Art zurück, die `r` hat:

```fuga finding=E-TYP-09@1
(match (and-then (Some 3) (fn [x] (* x 2))) ((Some y) y) ((None) 0))
```

Scheitert `f`, hat `and-then` keinen Wert; es fängt nicht ([[FAIL-26]]):

```fuga clean value=_
(match (and-then (Some 3) (fn [x] (Some (at! [1] x)))) ((Some y) y) ((None) 0))
```

Über einem Loch weiß niemand, ob es ein `Result` oder eine `Option` ist; auch ein Fall mit einem Feld des Fehlers ist dann kein Fehler ([[TYPE-07]]):

```fuga clean value=_ unfinished=1
(match (and-then _ (fn [x] (Ok (* x 10)))) ((Ok v) "ok") ((Err f) f.text))
```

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
