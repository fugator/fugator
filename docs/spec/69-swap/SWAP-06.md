---
type: rule
id: SWAP-06
title: "Genau eine Instanz an einer Bindung"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 3c"
implementation: "`instances` ([[SWAP-04]]) gibt einer Instanz, die an einer Bindung auf beiden Seiten allein übrig bleibt, die der anderen Seite, auch mit anderem Operator; ein `for-each` zählt dabei nicht ([[SWAP-07]])"
---
# SWAP-06 Genau eine Instanz an einer Bindung

> (c) Bleibt an einer Bindung auf beiden Seiten genau eine Instanz übrig, ist es dieselbe, auch wenn der Operator anders heißt.

Aus Schritt 3c ([[ADR-0074]], Satz N37). `schritte` heißt in Fassung B `zaehle`; die Instanz an `s` ist dieselbe, und `n` zählt weiter. Das Beispiel des Dokuments lässt den Körper gleich; dann gäbe auch eine Ablehnung 4, 5, 6, deshalb ändert ihn Fassung B hier:

```fuga clean value=1,2,3,5,7,9
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [s (schritte 1)] s)
;; === swap 3
(defop zaehle [(d Int)] -> Int
  (let [n (+ (prev n 0) (* 2 d))] n))
(let [s (zaehle 1)] s)
```

Ohne Bindung gibt es diesen Schritt nicht: Die Zelle geht verloren, und ohne `confirm` wird der Swap abgelehnt:

```fuga clean value=1,2,3,4,5,6
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(+ (schritte 1) 0)
;; === swap 3
(defop zaehle [(d Int)] -> Int
  (let [n (+ (prev n 0) (* 2 d))] n))
(+ (zaehle 1) 0)
```
