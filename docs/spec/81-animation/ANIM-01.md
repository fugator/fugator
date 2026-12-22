---
type: rule
id: ANIM-01
title: "Die Animation"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-01 Die Animation

> Eine Animation ist ein unveränderlicher Wert wechselnder Größe.

Satz N24 ([[ADR-0105]], F6), wie eine Kurve ([[DRAW-01]]). Wechselnder Größe: Animationen mit verschieden vielen Schlüsseln haben denselben Typ, und ein `if` kann beide geben; im ersten Tick hat die Animation einen Schlüssel, im zweiten zwei:

```pycon
>>> zwei = '''(defrecord Wert (t Duration) (v Float))
... (let [n (+ (prev n 0) 1)
...       a (Wert :t (seconds 0) :v 0.0)
...       b (Wert :t (seconds 1) :v 1.0)]
...   (if (= n 1) (anim (list a)) (anim (list a b))))'''
>>> [show_value(v) for v, _ in run_ticks(read(zwei), 2)]
['anim[(Wert :t (Duration 0) :v 0.0)]', 'anim[(Wert :t (Duration 0) :v 0.0)|(Wert :t (Duration 254016000000) :v 1.0)]']
```

```fuga clean
(defrecord Wert (t Duration) (v Float))
(let [n (+ (prev n 0) 1)
      a (Wert :t (seconds 0) :v 0.0)]
  (if (= n 1) (anim (list a)) (anim (list a a a a))))
```

Ein Pool trägt Werte fester Größe ([[COLL-15]]), also keine Animationen:

```fuga finding=E-TYP-09@2
(defrecord Wert (t Duration) (v Float))
(count (pool (Anim Wert) :capacity 2 :domain :cpu))
```

Unveränderlich: Keine Form ändert eine Animation. Ob zwei Animationen gleich sind, sagt das Paket nicht; `=` an einer Animation kennt nur die Bibliothek ([[IFACE-07]]), und dort hält das Modell an:

```fuga clean open=library
(defrecord Wert (t Duration) (v Float))
(let [a (anim (list Wert))] (= a a))
```

## Modell

Dass eine Animation keine feste Größe hat, weiß `unfixed` in [[54-types]].

```python
EQUALITY.append(lambda typ, node, t: ONLY_LIBRARY if typ.name == ANIM else None)
```
