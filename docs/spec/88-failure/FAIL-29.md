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

Ein Startwert sagt seinen Typ allein ([[PREV-07]]); hier fehlt in Tick 3 das dritte Element, und der Fehler geht in die Zelle:

```fuga clean value=0,6,-1
(let [t (+ (prev t 0) 1)
      w (catch (at! [5 6] t))
      gut (prev w (Ok 0))]
  (match gut ((Ok v) v) ((Err e) -1)))
```

Sagt eine andere Stelle, was für ein Fehler es ist, gilt die:

```fuga clean value=1
(defenum Grund (KeinNetz))
(match (if true (Ok 1) (Err (KeinNetz))) ((Ok v) v) ((Err (KeinNetz)) 0))
```

Ein Loch daneben kann es noch sagen ([[TYPE-35]]), hier mit `(Err (KeinNetz))`:

```fuga clean value=1 unfinished=3
(defenum Grund (KeinNetz))
(let [r (if false (Ok 1) (Err (KeinNetz)))
      n (prev r (if true (Ok 1) _))]
  1)
```

## Modell

```python
def errors_left_open(t, types, waits, free):
    """What nothing has fixed as the type of the error of a Result in these types is Error."""
    todo = [resolved(typ) for typ in types]
    while todo:
        typ = todo.pop()
        if isinstance(typ, Con):
            if of_result(typ, t) and plain(resolved(typ.args[1])) and resolved(typ.args[1]) not in free:
                unify(typ.args[1], ERROR, t.trail)
            todo += [resolved(a) for a in typ.args]


FAILING.append(errors_left_open)
```
