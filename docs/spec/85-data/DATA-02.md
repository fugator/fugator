---
type: rule
id: DATA-02
title: "`pair`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-02 `pair`

> `(pair a b)` ist das Paar aus `a` und `b`.

Satz N24 zu P7 ([[ADR-0112]]).

```fuga clean value=1
(let [p (pair 1 "a")] p.first)
```

```fuga finding=E-AUFRUF-01@1
(pair 1)
```

Wie das Modell ein Paar zeigt:

```pycon
>>> show_value(run_program(read('(pair 1 "a")'), 1)[0])
'(pair 1 "a")'
```

Eine Funktion ist kein Teil eines Paars: Der Typ jedes Teils ist eine Typvariable von `pair`, und keine steht für eine Funktion ([[FN-27]]):

```fuga finding=E-FUNKTION-03@1
(let [p (pair 1 (fn [x] (not x)))] 1)
```

Ein Paar ist kein eigener Record: `with` nimmt es nicht ([[REC-11]]), wie einen `Vec2`.

```fuga finding=E-TYP-09@1
(let [p (with (pair 1 2) :first 3)] p.first)
```

## Modell

```python
data_signature('pair', [A_T, B_T], pair_of(A_T, B_T))


@form('pair')
def eval_pair(node, env, run):
    return PairValue(*library_values('pair', node, env, run))
```
