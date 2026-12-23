---
type: rule
id: FAIL-29
title: "Der Fehler eines `Result` ist ohne Angabe ein `Error`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-29 Der Fehler eines `Result` ist ohne Angabe ein `Error`

> Legt nichts den Typ des Fehlers in einem `Result` fest, ist er `Error`.

## Modell

```python
def errors_left_open(t):
    """What nothing has fixed as the type of the error of a Result is Error."""
    todo = [resolved(typ) for typ in [*t.types.values(), *t.own.values()]]
    while todo:
        typ = todo.pop()
        if isinstance(typ, Con):
            if typ.name == RESULT and plain(resolved(typ.args[1])):
                unify(typ.args[1], ERROR, t.trail)
            todo += [resolved(a) for a in typ.args]


NUMBERS.append(errors_left_open)
```
