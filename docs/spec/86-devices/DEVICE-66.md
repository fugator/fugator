---
type: rule
id: DEVICE-66
title: "output in einem Operator"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`eval_output` in [[62-effects]]"
---
# DEVICE-66 output in einem Operator

> Ein Operator darf mit `output` an jeden Ausgang des Programms ausgeben.

Satz N66 zu F5, Z8 ([[ADR-0124]]). An die Ports einer Island sendet ein Operator nicht ([[EFFECT-07]]); an einen Ausgang des Programms darf er ausgeben.

```fuga clean value=() effects=0.5->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defop helligkeit [(x Float)] -> Unit
  (output licht.front x))
(helligkeit 0.5)
```
```fuga clean value=() effects=1x1[0.5]->main size=1x1
(defop zeige [(x Float)] -> Unit
  (output main (generate (rel 1.0) (fn [p] x))))
(zeige 0.5)
```

Einen Ausgang, den es nicht gibt, meldet [[PORT-49]] auch dort:

```fuga finding=E-PORT-04@2
(defop zeige [(x Float)] -> Unit
  (output licht.front x))
(zeige 0.5)
```
