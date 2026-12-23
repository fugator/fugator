---
type: rule
id: ANIM-14
title: "Schlüssel nach dem letzten Stück"
status: decided
decisions:
  - "[[ADR-0105]]"
implementation: "`last_anchor` in [[ANIM-13]] nimmt den Anker am Ende des letzten vollen Stücks ([[DRAW-08]]); die Warnung zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]])."
---
# ANIM-14 Schlüssel nach dem letzten Stück

> Ein oder zwei Schlüssel nach dem letzten vollen Stück zählen nicht und geben eine Warnung zur Laufzeit.

Satz N35a ([[ADR-0105]], P13), wie bei einer Kurve ([[DRAW-11]]). Ohne volles Stück ist der erste Schlüssel der Anker ([[ANIM-13]]), und ein oder zwei danach zählen ebenso nicht. Aus fünf Schlüsseln zählt der fünfte nicht: Nach 3 s hält die Animation den vierten, auch zu der Zeit des fünften:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> at = lambda keys, x: first_value(wert + f'(match (anim-at (anim (list {keys})) (seconds {x})) ((Some k) k.v) (_ -1.0))')
>>> fuenf = '(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 0.0) (Wert :t (seconds 2) :v 1.0) (Wert :t (seconds 3) :v 1.0) (Wert :t (seconds 4) :v 9.0)'
>>> [at(fuenf, x) for x in (3, 4, 5)]
['1.0', '1.0', '1.0']
>>> [at('(Wert :t (seconds 1) :v 2.0) (Wert :t (seconds 2) :v 9.0) (Wert :t (seconds 3) :v 9.0)', x) for x in (0, 2, 5)]
['2.0', '2.0', '2.0']
```
