---
type: rule
id: ANIM-12
title: "Vor dem ersten und nach dem letzten Anker"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-12 Vor dem ersten und nach dem letzten Anker

> Liegt x in keinem Stück, ist der Schlüssel der erste Anker, wenn x vor ihm liegt, und sonst der letzte, jeweils mit `t` = x.

Satz N34 unter Karte K3 A ([[ADR-0105]]: „A: Halten“, 22.12.2026, 13:37:41 UTC). Halten springt nie; eine aufgenommene Bewegung endet dort, wo der Mensch am Fader sie enden ließ. Das Beispiel der Karte, (0 s, 0.0), (1 s, 0.2), (2 s, 0.2), (3 s, 0.1), ein Stück: zu 2 s 0.16296296, zu 2.5 s 0.1412037, zu 3 s und danach 0.1, zu −1 s 0.0:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> at = lambda keys, x: first_value(wert + f'(match (anim-at (anim (list {keys})) (seconds {x})) ((Some k) k.v) (_ -1.0))')
>>> [at('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 0.2) (Wert :t (seconds 2) :v 0.2) (Wert :t (seconds 3) :v 0.1)', x) for x in (2, '2.5', 3, 5, -1)]
['0.16296295821666718', '0.14120370149612427', '0.10000000149011612', '0.10000000149011612', '0.0']
```

Wer eine Schleife will, rechnet die Zeit selbst, mit `cycle` ([[TIME-12]], [[TIME-19]]): Zu 5 s ist es dann der Wert zu 2 s:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> first_value(wert + '(let [x (seconds 5) s (seconds 3)] (match (anim-at (anim (list (Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 0.2) (Wert :t (seconds 2) :v 0.2) (Wert :t (seconds 3) :v 0.1))) (seconds (* (cycle x s) (seconds s)))) ((Some k) k.v) (_ -1.0)))')
'0.16296295821666718'
```

## Modell

```python
def held_key(a, x):
    first = a.keys[0]
    return timed_key(first if x < key_time(first) else last_anchor(a), x)
```
