---
type: rule
id: ANIM-15
title: "Zeiten, die nicht wachsen"
status: decided
decisions:
  - "[[ADR-0105]]"
implementation: "`anim` ([[ANIM-05]]) rechnet weiter; die Warnung zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]])."
---
# ANIM-15 Zeiten, die nicht wachsen

> Ist die Zeit eines Ankers nicht größer als die des vorigen, gibt `anim` eine Warnung zur Laufzeit.

Satz N36 ([[ADR-0105]], P14). Gerechnet wird trotzdem: `anim-at` nimmt das erste Stück, in dem x liegt ([[ANIM-08]]), und in keinem gilt [[ANIM-12]]. (0 s, 0), (1 s, 0), (2 s, 1), (0 s, 1) geben eine Warnung; kein x liegt im Stück von 0 s bis 0 s, und `anim-at` gibt vor 0 s den ersten Anker, ab 0 s den letzten, mit dem Wert 1:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> at = lambda keys, x: first_value(wert + f'(match (anim-at (anim (list {keys})) (seconds {x})) ((Some k) k.v) (_ -1.0))')
>>> [at('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 0.0) (Wert :t (seconds 2) :v 1.0) (Wert :t (seconds 0) :v 1.0)', x) for x in (-1, 0, 2)]
['0.0', '1.0', '1.0']
```
