---
type: rule
id: STORE-27
title: "Nachspielen führt nichts aus"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "kein eigener Code: das Modell spielt keinen Tick nach; `restart` ([[65-stored]]) gibt einer Island, die wieder aufnimmt, ihre Zellen mit, und sie rechnet nur Ticks, die sie noch nicht gerechnet hat"
---
# STORE-27 Nachspielen führt nichts aus

> Wird ein Tick nachgespielt (Swap zurücknehmen, Rückfall, Nachzügler, `:resume`), wird nichts ausgeführt, auch nicht, was das Replay anders rechnet als das Original.

Aus N19 Punkt 3, Satz 1 ([[ADR-0074]], Satz N27), mit den Wörtern aus N23. Von den Fällen in der Klammer kennt das Modell nur `:resume`; die übrigen gehören zum Ablauf eines Swaps (Kasten `probation` in [[69-swap]]). Die Island aus F3 mit `:resume true` sendet im zweiten Lauf nur in ihren Ticks 4 und 5; was sie bis Tick 3 gesendet hat, sendet sie nicht noch einmal:

```fuga clean value=0,1,2,0,4,5,6
(defisland zaehler :tick 60 :resume true
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehler n)
;; === restart 3
```
