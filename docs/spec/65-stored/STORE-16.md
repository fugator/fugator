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

`at_start` gibt, was ein `Stored` beim Beginn des Laufs hält: was unter seinem Namen vorhanden ist, sonst unter dem ersten früheren Namen aus `:was`, unter dem etwas vorhanden ist ([[STORE-18]]); nur wo nichts ist, rechnet es `:else`, mit den Definitionen des Programms.

```python
def at_start(islands, name):
    """What a Stored holds when the run begins."""
    pairs = read_parts(declarations(islands.trees)[name], 1)[1]
    was = option(pairs, ':was')
    for n in [name] + ([w.text for w in was.items] if was is not None else []):
        if n in islands.kept:
            return islands.kept[n]
    env = Env({}, {})
    for define in DEFINED:
        define(islands.trees, env)
    return evaluate(option(pairs, ':else'), env, Run({}, {}, types=types_of(islands.trees)))
```
