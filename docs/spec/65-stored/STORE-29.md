---
type: rule
id: STORE-29
title: "Ein Start mit geändertem Programm"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "N12 Punkt 3"
implementation: "`restart` ([[65-stored]]) beginnt den neuen Lauf mit dem alten Programm und den Zellen der Islands, die wieder aufnehmen, und tut dann den Swap auf das neue (`SWAPS`, [[69-swap]])"
---
# STORE-29 Ein Start mit geändertem Programm

> Ein Start mit geändertem Programm ist erst Nachspielen und dann ein Swap beim Start.

Aus N12 Punkt 3, Satz 1 ([[ADR-0074]], Satz N29). Nachgespielt wird im Modell nichts ([[STORE-27]]): Die Island nimmt mit ihren Zellen wieder auf, und dann geschieht der Swap. Die Island aus F3 mit `:resume true` sendet im zweiten Lauf `(* 10 k)`; `k` ist zugeordnet ([[SWAP-08]]) und hält 3, also sendet sie 40 und 50:

```fuga clean value=0,1,2,0,40,50
(defisland zaehler :tick 60 :resume true
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehler n)
;; === restart 3
(defisland zaehler :tick 60 :resume true
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send (* 10 k) -> n)))
(port zaehler n)
```
