---
type: rule
id: ANIM-10
title: "Felder entlang des Stücks"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-10 Felder entlang des Stücks

> Die Felder aus `Float`, Vektoren und `Color` gehen nach der Formel von [[DRAW-09]] mit u statt t.

Satz N32 ([[ADR-0105]], F6), wie die Felder einer Kurve ([[DRAW-12]]). Die Animation aus F6, (0 s, 0.0), (1 s, 0.0), (2 s, 1.0), (3 s, 1.0), läuft langsam an und langsam aus: zu 0.75 s 0.15625, zu 1.5 s 0.5:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> at = lambda keys, x: first_value(wert + f'(match (anim-at (anim (list {keys})) (seconds {x})) ((Some k) k.v) (_ -1.0))')
>>> [at('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 0.0) (Wert :t (seconds 2) :v 1.0) (Wert :t (seconds 3) :v 1.0)', x) for x in ('0.75', '1.5')]
['0.15625', '0.5']
```

`wuchs` aus SZ-17, (0 s, 1.0), (1 s, 1.0), (2 s, 2.0), (3 s, 2.0), lässt den Mond in drei Sekunden auf das Doppelte wachsen:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> at = lambda keys, x: first_value(wert + f'(match (anim-at (anim (list {keys})) (seconds {x})) ((Some k) k.v) (_ -1.0))')
>>> [at('(Wert :t (seconds 0) :v 1.0) (Wert :t (seconds 1) :v 1.0) (Wert :t (seconds 2) :v 2.0) (Wert :t (seconds 3) :v 2.0)', x) for x in ('0.5', 1, '1.5', 3)]
['1.0740740299224854', '1.2592591047286987', '1.5', '2.0']
```

Mit Vektoren je Komponente: Schlüssel (0 s, (0, 0, 0)), (1 s, (1, 1, 0)), (2 s, (2, 1, 0)), (3 s, (3, 0, 0)) geben zu 1.5 s (1.5, 0.75, 0.0):

```pycon
>>> first_value('''(defrecord Flug (t Duration) (pos Vec3))
... (match (anim-at (anim (list (Flug :t (seconds 0) :pos (vec3 0.0 0.0 0.0)) (Flug :t (seconds 1) :pos (vec3 1.0 1.0 0.0))
...                             (Flug :t (seconds 2) :pos (vec3 2.0 1.0 0.0)) (Flug :t (seconds 3) :pos (vec3 3.0 0.0 0.0))))
...                 (seconds 1.5))
...   ((Some k) k.pos) (_ (vec3 0.0 0.0 0.0)))''')
'(1.5 0.75 0.0)'
```

## Modell

```python
def key_at(piece, x):
    """The key of a piece at x: its Float, vector and Color fields by DRAW-09 with u, the others from the anchor at its
    start (ANIM-11)."""
    ws, start = weights(share_in(piece, x)), piece[0]
    return timed_key(Record(start.name, tuple((name, weighted(ws, [dict(k.fields)[name] for k in piece]) if along(value) else value)
                                              for name, value in start.fields)), x)
```
