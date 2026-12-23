---
type: rule
id: ANIM-18
title: "Keiner oder einer"
status: decided
decisions:
  - "[[ADR-0105]]"
implementation: "`fitted_keys` in [[ANIM-16]] gibt die gezählten Schlüssel, wenn es weniger als zwei sind"
---
# ANIM-18 Keiner oder einer

> Bleibt kein Schlüssel, ergibt `fit-anim` die leere Animation, bleibt einer, die Animation aus ihm allein.

Satz N39 ([[ADR-0105]], F8). Anders als bei `fit-curve` ([[DRAW-75]]) nicht viermal: Ein Schlüssel allein ist schon ein Anker ohne Stück ([[ANIM-13]]).

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> first_value(wert + '(fit-anim (list Wert) :tolerance 0.1)')
'anim[]'
>>> first_value(wert + '(fit-anim (list (Wert :t (seconds 1) :v 2.0) (Wert :t (seconds 1) :v 3.0)) :tolerance 0.1)')
'anim[(Wert :t (Duration 254016000000) :v 2.0)]'
```
