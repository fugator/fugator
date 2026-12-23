---
type: rule
id: ANIM-13
title: "Ein Schlüssel allein"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-13 Ein Schlüssel allein

> Ein Schlüssel allein ist ein Anker ohne Stück.

Satz N35 ([[ADR-0105]], P13). Er ist der erste und der letzte Anker zugleich, und `anim-at` gibt unter Karte K3 A zu jeder Zeit ihn ([[ANIM-12]]); so beginnt eine Aufnahme, bevor ihr zweiter Schlüssel kommt:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> at = lambda keys, x: first_value(wert + f'(match (anim-at (anim (list {keys})) (seconds {x})) ((Some k) k.v) (_ -1.0))')
>>> [at('(Wert :t (seconds 2) :v 3.0)', x) for x in (0, 2, 9)]
['3.0', '3.0', '3.0']
```

## Modell

```python
def last_anchor(a):
    """The anchor at the end of the last full piece; the first key, where there is none."""
    return a.keys[3 * len(anim_pieces(a))]
```
