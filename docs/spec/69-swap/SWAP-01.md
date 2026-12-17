---
type: rule
id: SWAP-01
title: "Ganz oder gar nicht"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "N1 Invariante 5"
implementation: "`swap` ([[69-swap]]) baut den neuen Lauf ganz, bevor es ihn gibt, und gibt den alten unverändert zurück, wenn es ihn ablehnt ([[SWAP-14]])"
---
# SWAP-01 Ganz oder gar nicht

> Für Programm und Zustand gilt ein Swap ganz oder gar nicht; eine Ablehnung ändert nichts.

Aus N1 Invariante 5, ohne den Satz zur Außenwelt ([[ADR-0074]], Satz N32). Die umbenannte Bindung aus Z7 ohne `confirm`: Der Swap verlöre die Zelle von `n` ([[SWAP-12]]) und wird abgelehnt; Fassung A läuft weiter, und keine Zelle bekommt etwas aus Fassung B. Mit `confirm` gilt Fassung B ganz, und `zahl` beginnt mit seinem Startwert ([[SWAP-13]]):

```fuga clean value=1,2,3,4,5,6
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3
(let [zahl (+ (prev zahl 0) 1)]
  (* 10 zahl))
```

```fuga clean value=1,2,3,10,20,30
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3 confirm
(let [zahl (+ (prev zahl 0) 1)]
  (* 10 zahl))
```
