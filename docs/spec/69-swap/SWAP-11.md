---
type: rule
id: SWAP-11
title: "Nur bei verträglichem Typ"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 4"
---
# SWAP-11 Nur bei verträglichem Typ

> In beiden Fällen nur bei verträglichem Typ, sonst entscheidet E17.

Aus Schritt 4, Satz 4 ([[ADR-0074]], Satz N42). Was E17 entscheidet, gehört zum Ablauf eines Swaps (Kasten `shapes` in [[69-swap]]); das Modell nimmt eine Zelle nur, wo ihr Typ gleich bleibt, und hält sonst an:

```fuga clean open=shapes ticks=4
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3
(let [n (+ (prev n 0.0) 1.0)]
  n)
```

## Modell

```python
def fits(p, here, there):
    """A cell is taken over only where its type stays; where it changes, E17 decides (box shapes)."""
    ta, tb = p.a.types.get(here and here.path), p.b.types.get(there and there.path)
    if ta != tb:
        raise Unspecified('shapes', f'die Zelle in Zeile {here.line} hat in der neuen Fassung den Typ {tb}, nicht {ta}')
```
