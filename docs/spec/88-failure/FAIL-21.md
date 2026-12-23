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

## Modell

```python
@typer('catch')
def type_catch(node, t):
    return result_type(no_function(type_of(node.items[1], t), node, t), ERROR)


@form('catch')
def eval_catch(node, env, run):
    value = tried(evaluate, node.items[1], env, run)
    return Case('Err', (error_of(value),)) if isinstance(value, NoValue) else Case('Ok', (value,))


OWN_NEEDS.append('catch')
```
