---
type: rule
id: ANIM-06
title: "Anker und Griffe"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-06 Anker und Griffe

> Die Schlüssel einer Animation wechseln als Anker und Griffe, A G G A G G A …, und je zwei Anker mit den zwei Griffen zwischen ihnen sind ein Stück.

Satz N28 ([[ADR-0105]], F6), wie die Eckpunkte einer Kurve ([[DRAW-08]]). Langsam an und langsam aus schreibt man mit Griffen gleich den Ankern; ein Griff zieht den Wert zu sich, ohne dass die Animation durch ihn geht. Hier liegen beide Griffe bei 3.0, und bei 1 s ist der Wert 2.0, in binary32 knapp darunter:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> at = lambda keys, x: first_value(wert + f'(match (anim-at (anim (list {keys})) (seconds {x})) ((Some k) k.v) (_ -1.0))')
>>> at('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 3.0) (Wert :t (seconds 2) :v 3.0) (Wert :t (seconds 3) :v 0.0)', 1)
'1.999999761581421'
```

Sieben Schlüssel sind zwei Stücke; der vierte ist der Anker, an dem sie sich treffen:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> at = lambda keys, x: first_value(wert + f'(match (anim-at (anim (list {keys})) (seconds {x})) ((Some k) k.v) (_ -1.0))')
>>> sieben = '(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 0.0) (Wert :t (seconds 2) :v 1.0) (Wert :t (seconds 3) :v 1.0) (Wert :t (seconds 4) :v 1.0) (Wert :t (seconds 5) :v 2.0) (Wert :t (seconds 6) :v 2.0)'
>>> [at(sieben, x) for x in (3, 4.5, 6)]
['1.0', '1.5', '2.0']
```

## Modell

```python
def anim_pieces(a):
    """The pieces of an animation: each two anchors with the two handles between them (DRAW-08)."""
    return bezier_pieces(a.keys)
```
