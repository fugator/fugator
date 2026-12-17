---
type: rule
id: SWAP-02
title: "Eine reine Wertänderung"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "N1 Invariante 1"
implementation: "kein eigener Code: `moved` ([[69-swap]]) findet jede Zelle an ihrer Stelle wieder ([[SWAP-08]]), und `swap` gibt ihr den Wert, den sie hielt"
---
# SWAP-02 Eine reine Wertänderung

> Eine reine Wertänderung ändert keine Zelle.

Aus N1 Invariante 1, Satz 2 ([[ADR-0074]], Satz N33). Z7, *Wert geändert*: Nach dem Swap hält `n` 3 und zählt in Zweierschritten weiter:

```fuga clean value=1,2,3,5,7,9
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3
(let [n (+ (prev n 0) 2)]
  n)
```

Ein Swap ohne Änderung ändert nichts ([[ZS-26]]):

```fuga clean value=1,2,3,4,5,6
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3
(let [n (+ (prev n 0) 1)]
  n)
```
