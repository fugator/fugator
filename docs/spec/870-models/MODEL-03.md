---
type: rule
id: MODEL-03
title: "Eine Figur, die nicht da ist"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-03 Eine Figur, die nicht da ist

> Bis zum ersten gelesenen Inhalt sind alle Listen von `(model x)` leer.

Satz N3 ([[ADR-0200]]). Sie zeichnet nichts, und alles andere läuft weiter; wer etwas anderes zeigen will, fragt `ok?` ([[FILE-69]]):

```fuga clean value=[0|0|0|0]
(Model puppe :file "puppe.fbx")
(let [m (model puppe)] [(count m.joints) (count m.motions) (count m.parts) (count m.images)])
```

```fuga clean value=1,1,1,0
(Model puppe :file "puppe.fbx" :watch true)
(let [m (model puppe)] (if (ok? puppe) (count m.motions) 1))
;; @ 4 puppe (Model)
```

## Modell

```python
def last_model(turn, name):
    """The last content of a Model that could be read, as this tick sees it; one of empty lists before the first."""
    islands = turn.islands
    arrived = [l.value for l in islands.letters.get((name, CONTENT), []) if l.value is not None and islands.arrival(l, turn, None) <= turn.k]
    return (arrived or [islands.loaded.get(name, NOTHING_THERE)])[-1]


NOTHING_THERE = Record('Model', tuple((f, ()) for f in LISTS))
```
