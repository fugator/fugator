---
type: rule
id: ANIM-09
title: "Der Anteil im Stück"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-09 Der Anteil im Stück

> In einem Stück von Anker a bis Anker d ist der Anteil u = (x − a.t)/(d.t − a.t), aus dem genauen Bruch einmal gerundet zur nächsten `Float`, bei Gleichstand zu der mit gerader letzter Stelle.

Satz N31 ([[ADR-0105]], F6), wie `(seconds t)` einer `Duration` ([[TIME-10]]). Die Zeit läuft je Stück gleichmäßig; die Zeiten der Griffe zählen nicht. Zu 1 s ist u = 1/3, einmal gerundet 0.33333334, und der Wert der Animation aus F6 ist 0.25925925:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> at = lambda keys, x: first_value(wert + f'(match (anim-at (anim (list {keys})) (seconds {x})) ((Some k) k.v) (_ -1.0))')
>>> at('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 0.0) (Wert :t (seconds 2) :v 1.0) (Wert :t (seconds 3) :v 1.0)', 1)
'0.25925925374031067'
```

Die Zeiten der Griffe zählen nicht: Liegen beide Griffe bei 0 s statt auf den Dritteln, gibt dieselbe Animation dieselben Werte:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> at = lambda keys, x: first_value(wert + f'(match (anim-at (anim (list {keys})) (seconds {x})) ((Some k) k.v) (_ -1.0))')
>>> at('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 0) :v 1.0) (Wert :t (seconds 3) :v 1.0)', 1) == at('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 0.0) (Wert :t (seconds 2) :v 1.0) (Wert :t (seconds 3) :v 1.0)', 1)
True
```

## Modell

```python
def share_in(piece, x):
    a, d = key_time(piece[0]).units, key_time(piece[3]).units
    return rounded(x.units - a, d - a, False, 'der Anteil u einer Animation')
```
