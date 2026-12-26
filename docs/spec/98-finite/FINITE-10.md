---
type: rule
id: FINITE-10
title: "Enums, Kurven, Netze und Animationen"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`IN_ORDER` in [[FINITE-06]]"
---
# FINITE-10 Enums, Kurven, Netze und Animationen

> Was in einem Fall eines Enums steht, zählt wie Felder eines Records, und die Eckpunkte einer `Curve`, eines `Mesh` oder die Schlüssel einer `Anim` zählen wie Elemente einer Liste.

Satz N34 zu P5 ([[ADR-0162]]).

```fuga clean value=[1.0|7.0],[1.0|8.0],[3.0|9.0]
(defenum Form (Punkt) (Kreis (r Float) (hoch Float)))
(let [t (+ (prev t 0) 1)
      f (Kreis (if (= t 2) (/ 1.0 0.0) (float t)) (+ 6.0 (float t)))
      d (prev f (Punkt))]
  (match f ((Kreis r hoch) [r hoch]) ((Punkt) [0.0])))
```

Ein Eckpunkt, der kaputt ist, bleibt, wo er war; der Rest der Kurve bewegt sich:

```pycon
>>> text = '''(let [t (+ (prev t 0) 1)
...       f (float t)
...       c ({0} [(vec2 (if (= t 2) (/ 0.0 0.0) f) 0.0) (vec2 f 1.0) (vec2 0.0 1.0)])
...       d (prev c ({0} (list Vec2)))]
...   c)'''
>>> [show_value(c) for c, effects in run_ticks(read(text.format('curve')), 2, ())]
['curve[(1.0 0.0)|(1.0 1.0)|(0.0 1.0)]', 'curve[(1.0 0.0)|(2.0 1.0)|(0.0 1.0)]']
>>> [show_value(m) for m, effects in run_ticks(read(text.format('mesh')), 2, ())]
['mesh[(1.0 0.0)|(1.0 1.0)|(0.0 1.0)]', 'mesh[(1.0 0.0)|(2.0 1.0)|(0.0 1.0)]']
```

Die Zeit eines Schlüssels ist eine `Duration` und immer endlich, seine Haltung nicht; hier wird sie in Tick 2 kaputt:

```fuga clean value=1.0,1.0,3.0
(defrecord Wert (t Duration) (v Float))
(let [t (+ (prev t 0) 1)
      x (if (= t 2) (/ 1.0 0.0) (float t))
      a (anim (list (Wert :t (seconds 1) :v x)))
      d (prev a (anim (list Wert)))]
  (match (anim-at a (seconds 1)) ((Some k) k.v) (_ -1.0)))
```
