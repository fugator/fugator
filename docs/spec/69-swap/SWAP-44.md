---
type: rule
id: SWAP-44
title: "Ein Zuordnungshinweis wirkt einmal"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`hints_of` ([[69-swap]]) übergeht ein `Moved`, das in der laufenden Fassung schon steht"
---
# SWAP-44 Ein Zuordnungshinweis wirkt einmal

> Ein Zuordnungshinweis wirkt nur in dem Swap, der ihn einführt.

Satz 13 ([[ADR-0144]]), nach N8 („`Moved` wirkt in dem Swap, der es einführt“). Der zweite Swap führt das `Moved` nicht ein. Hier gäbe es wieder ein `a` und ein `b`, und die Namen ordnen sie zu:

```fuga finding=W-HINWEIS-28@6 value=1,2,12,113,214
(let [a (+ (prev a 0) 1)] a)
;; === swap 2
(Moved [main a] [main b])
(let [b (+ (prev b 0) 10)] b)
;; === swap 3
(Moved [main a] [main b])
(let [b (+ (prev b 0) 1)
      a (+ (prev a 0) 100)]
  (+ a b))
```

Der dritte Swap führt es wieder ein, denn die Fassung davor hatte es nicht mehr:

```fuga clean value=1,2,12,112,212,1212
(let [a (+ (prev a 0) 1)] a)
;; === swap 2
(Moved [main a] [main b])
(let [b (+ (prev b 0) 10)] b)
;; === swap 3
(Moved [main b] [main a])
(let [a (+ (prev a 0) 100)] a)
;; === swap 5
(Moved [main a] [main b])
(let [b (+ (prev b 0) 1000)] b)
```
