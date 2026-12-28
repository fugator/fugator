---
type: rule
id: LAG-12
title: "Ein Swap"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`session_after` und `begin` in [[65-stored]]"
---
# LAG-12 Ein Swap

> Ein Swap zur Show-Zeit T gilt in jeder Island ab dem ersten gerechneten Tick, dessen Zeit nicht vor T liegt.

Satz R12 ([[ADR-0181]]). E19 Regel 5: „Jede geänderte Island wechselt an ihrem ersten Tick ab T“. Fällt der Tick bei T aus, wechselt der nächste. `main` rechnet Tick 0 und nach dem Hänger Tick 7 mit der neuen Fassung:

```fuga clean value=1,11,21
(let [n (+ (prev n 0) 1)] n)
;; @ 2 :stands 0.1
;; === swap 3
(let [n (+ (prev n 0) 10)] n)
```

Ein nachgeholter Tick vor T rechnet noch die alte Fassung. `welt` hat hier 120 Hz und steht ab ihrem Tick 4 für eine Zwanzigstelsekunde. Der Swap kommt nach Tick 3 von `main`, also bei Tick 6 von `welt`; die Ticks 4 und 5 holt sie mit der alten nach, 6 bis 10 mit der neuen:

```fuga clean value=0,2,4,4,4,46,66
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 4 welt :stands 0.0416
;; === swap 3
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 10)] (send n -> n)))
(port welt n)
```
