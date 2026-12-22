---
type: rule
id: DEVICE-100
title: "Ein fehlendes Ausgabegerät"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "keiner: Der Lauf fragt nur in `ok?`, ob ein Gerät da ist ([[DEVICE-44]])"
---
# DEVICE-100 Ein fehlendes Ausgabegerät

> Ob ein Gerät für Ton, Licht oder Nachrichten da ist, ändert außer `(ok? g)` nichts an dem, was ein Programm rechnet.

Satz N100 zu P12 ([[ADR-0124]]). So läuft die Show weiter, wenn der Tonrechner neu startet.

```fuga clean value=(),(),() effects="an"->arduino,"an"->arduino,"an"->arduino
(Serial arduino :device "COM3" :out [(wert Float :init 0.0)])
(send "an" -> arduino)
;; @ 1 arduino :gone
```
```fuga clean value=true,false effects=0.5->licht.front,0.5->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(do (output licht.front 0.5) (ok? licht))
;; @ 1 licht :gone
```
