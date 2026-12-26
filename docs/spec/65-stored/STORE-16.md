---
type: rule
id: STORE-16
title: ":else nur bei nicht vorhanden"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "E17 Regel 11"
---
# STORE-16 :else nur bei nicht vorhanden

> `:else` gilt nur bei "nicht vorhanden".

Aus E17 Regel 11, Satz 1 ([[ADR-0074]], Satz N16). Vor dem ersten Lauf ist nichts gespeichert, also gilt `:else`; im zweiten Lauf ist 5 vorhanden:

```fuga clean value=0,5
(Stored n :type Int :else 0)
(let [v (stored n)]
  (Save n 5)
  v)
;; === restart 1
```

Ein geänderter `:else` ändert nichts, wo etwas vorhanden ist ([[STORE-31]]):

```fuga clean value=0,5
(Stored n :type Int :else 0)
(let [v (stored n)]
  (Save n 5)
  v)
;; === restart 1
(Stored n :type Int :else 9)
(stored n)
```

## Modell

Nur wo unter keinem Namen etwas vorhanden ist ([[STORE-03]], [[STORE-18]]), rechnet `else_value` den Ausdruck hinter `:else`, mit den Definitionen des Programms:

```fuga clean value=6
(defop doppelt [(x Int)] -> Int
  (* 2 x))
(Stored a :type Int :else (doppelt 3))
(stored a)
```

```python
def else_value(trees, name):
    """What the :else of a Stored gives, with the definitions of the program."""
    env = Env({}, {})
    for define in DEFINED:
        define(trees, env)
    return as_start(evaluate(option(read_parts(declarations(trees)[name], 1)[1], ':else'), env, Run({}, {}, types=types_of(trees))))
```
