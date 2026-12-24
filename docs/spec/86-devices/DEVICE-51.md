---
type: rule
id: DEVICE-51
title: "Verschwinden kommt an wie eine Nachricht"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`deliver` in [[72-sources]] und `last_arrived` in [[86-devices]]"
---
# DEVICE-51 Verschwinden kommt an wie eine Nachricht

> Dass ein Gerät verschwindet oder wiederkommt, kommt in einer Island an wie eine Nachricht.

Satz N51 zu P19 ([[ADR-0124]]). Verschwindet ein Gerät zur selben Zeit, zu der es etwas liefert, zählt die Folge. `a` mit 120 Hz erfährt es früher als `main` ([[ISLAND-03]]):

```fuga clean value=0,2,4,5,5
(Gpio knopf :pin 17)
(defisland a :tick 120 :out [(n Int :init 0)]
  (let [k (+ (prev k 0) (if (ok? knopf) 1 0))] (send k -> n)))
(port a n)
;; @ 4 knopf :gone
```
```fuga clean value=true,true,true,false
(Gpio knopf :pin 17)
(ok? knopf)
;; @ 4 knopf :gone
```
