---
type: rule
id: FAIL-21
title: "`catch`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-21 `catch`

> `(catch e)` hat immer einen Wert: `(Ok v)`, wenn `e` den Wert `v` hat, und sonst `(Err f)` mit dem Fehler `f`; sein Typ ist `(Result T Error)`.

Satz S8a zu P8 ([[ADR-0125]]), nach Regel 7 in `ne-abschluss.md` 5.2b:

```fuga clean value=20,30,-1
(let [t (+ (prev t 0) 1)]
  (match (catch (at! [20 30] (- t 1))) ((Ok v) v) ((Err _) -1)))
```

Fangen und unverändert Weiterreichen ist wie nichts zu tun ([[ZS-31]]). Eine Funktion gibt auch `catch` nicht ([[FN-29]]):

```fuga finding=E-FUNKTION-01@1,W-HINWEIS-31@1
(match (catch (fn [x] (+ x 1))) ((Ok f) (f 1)) ((Err _) 0))
```

In einem GPU-Körper ist es ein Fehler ([[GPU-18]]).

## Modell

```python
@typer('catch')
def type_catch(node, t):
    return result_type(no_function(type_of(node.items[1], t), node, t), ERROR)


@form('catch')
def eval_catch(node, env, run):
    value = tried(evaluate, node.items[1], env, run)
    if isinstance(value, NoValue) and value.unfinished and HOLES in run.types:    # what stands in the hole will say whether e has a value (FIND-17)
        raise Missing(value)
    return Case('Err', (error_of(value),)) if isinstance(value, NoValue) else Case('Ok', (value,))
```
