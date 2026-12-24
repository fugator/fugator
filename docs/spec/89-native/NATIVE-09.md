---
type: rule
id: NATIVE-09
title: "Der Zustand ist ein gewöhnlicher Wert"
status: decided
implementation: "kein eigener Code: `state_operator` in [[83-state-operators]] legt ihn in eine Zelle, deren Typ der von `x` ist"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-09 Der Zustand ist ein gewöhnlicher Wert

> Der Zustand von `delay` ist ein gewöhnlicher Wert, wie der einer Zelle.

Satz N9 zu W1 ([[ADR-0131]]): „Zustand wenn möglich als gewöhnlicher Wert (dann gelten E16 und E17 ohne Sonderweg)“ (E18 Regel 6). `delay` hält Werte von `x` und sonst nichts. Darum gilt für seinen Zustand, was für jede Zelle gilt: Ein Swap findet ihn wieder ([[SWAP-18]], [[SWAP-19]]), eine Island mit `:resume` rechnet nach einem Neustart mit ihm weiter ([[STORE-23]]), und eine exakte Island darf ihn halten.

Hier hält eine Island mit `:resume true` nach drei Ticks 1, 2 und 3; nach dem Neustart geht es mit 1 und 2 weiter, während `main` neu beginnt und zuerst wieder `:init` liest:

```fuga clean value=0,1,1,0,1,2,3
(defisland welt :tick 60 :resume true
  :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (delay t 0.05) -> n)))
(port welt n)
;; === restart 3
```

Ändert ein Swap den Typ von `x`, sagt E17, was mit der Zelle wird ([[SWAP-11]]):

```fuga clean open=shapes ticks=3
(let [d (delay 1 0.05)] d)
;; === swap 2
(let [d (delay 1.5 0.05)] d)
```
