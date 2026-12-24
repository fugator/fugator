---
type: rule
id: DEVICE-27
title: "Was Gpio liefert"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`DEVICES` in [[86-devices]]"
---
# DEVICE-27 Was Gpio liefert

> Ein Gerät der Art `Gpio` hat die Ausgänge `pressed` und `released` vom Typ `(Events Unit)` und `held` vom Typ `Bool`.

Satz N27 zu P5 ([[ADR-0124]]). Zwei Drücke zwischen zwei Ticks zählen beide:

```fuga clean value=0,0,0,2,2,2,3
(Gpio knopf :pin 17)
(defisland zaehler :tick 60 :out [(anzahl Int :init 0)]
  (let [n (+ (prev n 0) (count (port knopf pressed)))] (send n -> anzahl)))
(port zaehler anzahl)
;; @ 2 knopf pressed
;; @ 3 knopf pressed
;; @ 8 knopf pressed
```
```fuga clean value=false,true,false
(Gpio knopf :pin 17)
(port knopf held)
;; @ 1 knopf held true
;; @ 3 knopf held false
;; @ 3 knopf released
```
