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

Satz S1c, Johannes' Antwort auf Karte 1 ([[ADR-0125]]); für diese eine Stelle weicht er von [[TYPE-13]] ab. Nichts sagt hier, was in einem `(Err …)` stünde:

```fuga clean value=1
(match (Ok 1) ((Ok v) v) ((Err _) 0))
```

Den Typ des Werts muss etwas festlegen, wie überall:

```fuga finding=E-TYP-01@1
(let [x (Err "kaputt")] 1)
```

Sagt eine andere Stelle, was für ein Fehler es ist, gilt die:

```fuga clean value=1
(defenum Grund (KeinNetz))
(match (if true (Ok 1) (Err (KeinNetz))) ((Ok v) v) ((Err (KeinNetz)) 0))
```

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
