---
type: rule
id: ANIM-21
title: "Teilen, wo ein Schlüssel zu weit liegt"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-21 Teilen, wo ein Schlüssel zu weit liegt

> Ist ein gezählter Schlüssel im Innern des Abschnitts weiter als `e` von dem entfernt, den das Stück zu seiner Zeit gibt, teilt der erste mit dem größten Abstand den Abschnitt, und beide Teile werden so gefittet, der vordere zuerst.

Satz N42 ([[ADR-0105]], F8), wie [[DRAW-78]]. Mit `e` = 1.0 bleibt (0 s, 0), (1 s, 1), (2 s, 0), (3 s, 0) ein Stück, Griffe 1.0 und 0.0; mit 0.1 teilt erst der Schlüssel bei 1 s und dann der bei 2 s ([[ANIM-20]]):

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> fit = lambda keys, e: run_ticks(read(wert + f'(fit-anim (list {keys}) :tolerance {e})'), 1, ())[0][0]
>>> vs = lambda a: [dict(k.fields)['v'] for k in a.keys]
>>> vs(fit('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 1.0) (Wert :t (seconds 2) :v 0.0) (Wert :t (seconds 3) :v 0.0)', 1.0))
[0.0, 1.0, 0.0, 0.0]
>>> len(fit('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 1.0) (Wert :t (seconds 2) :v 0.0) (Wert :t (seconds 3) :v 0.0)', 0.1).keys)
10
```

Bei 0, 4, 4 und 0 zu 0, 1, 2 und 3 s mit `e` = 0.5 liegen die Schlüssel bei 1 s und 2 s gleich weit vom einen Stück; der erste teilt, und der zweite liegt dann nah genug. Bei 0, 0, 1, 2 und 0 teilt erst der Schlüssel bei 3 s; vom Stück davor liegen dann beide zu weit, der bei 1 s um 0.63 und der bei 2 s um 0.70, und der mit dem größeren Abstand teilt. Danach liegt der bei 1 s nah genug und wird kein Anker:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> folge = lambda vs: ' '.join(f'(Wert :t (seconds {i}) :v {v})' for i, v in enumerate(vs))
>>> fit = lambda keys, e: run_ticks(read(wert + f'(fit-anim (list {keys}) :tolerance {e})'), 1, ())[0][0]
>>> zeiten = lambda a: [in_seconds(dict(k.fields)['t']) for k in a.keys[::3]]
>>> zeiten(fit(folge(['0.0', '4.0', '4.0', '0.0']), 0.5))
[0.0, 1.0, 3.0]
>>> zeiten(fit(folge(['0.0', '0.0', '1.0', '2.0', '0.0']), 0.5))
[0.0, 2.0, 3.0, 4.0]
```

Innerhalb von `e` bleibt der Fit an der Aufnahme, aber nicht auf ihr: Zwischen 2 s und 3 s schwingt der Wert ein wenig unter 0, am tiefsten bei 2⅓ s, weil er bei 2 s noch fällt. 2⅓ s lässt sich mit `seconds` nicht genau schreiben; dieselbe Aufnahme, dreimal so langsam, hat ihr Tal genau bei 7 s:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> first_value(wert + '(match (anim-at (fit-anim (list (Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 3) :v 1.0) (Wert :t (seconds 6) :v 0.0) (Wert :t (seconds 9) :v 0.0)) :tolerance 0.1) (seconds 7)) ((Some k) k.v) (_ 0.0))')
'-0.07407406717538834'
```

## Modell

```python
def fit_anim_section(ks, ms, i, j, e, out):
    """Fit the keys i to j: one piece, or split at the first key with the greatest distance above e."""
    piece = anim_piece(ks, ms, i, j)
    worst = None
    for k in range(i + 1, j):
        dist = key_distance(ks[k], key_at(piece, key_time(ks[k])))
        if dist > e and (worst is None or dist > worst[0]):
            worst = (dist, k)
    if worst is None:
        out.extend(piece[1:])
        return
    fit_anim_section(ks, ms, i, worst[1], e, out)
    fit_anim_section(ks, ms, worst[1], j, e, out)
```
