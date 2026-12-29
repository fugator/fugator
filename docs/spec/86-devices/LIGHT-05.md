---
type: rule
id: LIGHT-05
title: "Die Nummer des Universums"
status: decided
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Das Modell sendet nicht; es unterscheidet an der Zahl nur zwei Geräte ([[DEVICE-59]])"
---
# LIGHT-05 Die Nummer des Universums

> Die Zahl hinter `:universe` ist die Nummer, die in den Paketen steht, mit sACN wie mit Art-Net.

Satz aus [[ADR-0176]], so wie er bis dahin als Auslegung stand. sACN zählt seine Universen ab 1, Art-Net ab 0. `09-licht` und `venue-tour` schreiben mit `:art-net` ein `:universe 0`; das geht nur, wenn niemand die Zahl verschiebt. Zeigt ein Gerät seine Art-Net-Universen ab 1 an, heißt dort 1, was hier 0 ist.

```fuga clean value=true effects=0.5->licht.front
(DmxOut licht :universe 0 :protocol :art-net :address "10.0.0.7" :in [(front Float :at 1)])
(do (output licht.front 0.5) (ok? licht))
```
