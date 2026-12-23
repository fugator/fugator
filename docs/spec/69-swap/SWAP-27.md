---
type: rule
id: SWAP-27
title: "Struktur-Literal und Wert-Literal"
status: proposed
source: "nd-abschluss.md N23"
implementation: "`texts_of` ([[SWAP-05]]) lässt nur die Literale weg, deren Ort nicht unter `fixed` steht ([[SWAP-24]])"
---
# SWAP-27 Struktur-Literal und Wert-Literal

> Eigenschaft eines Parameters oder einer Angabe: Ein Literal dort ist Struktur (W8 Regeln 2 und 4, K6) | strukturell; das Literal dort ist ein Struktur-Literal, jedes andere ein Wert-Literal

Aus der Tabelle der Wörter in N23 (`nd-abschluss.md`, Block 4), zwei Spalten einer Zeile. Wo [[SWAP-05]] und [[SWAP-19]] „Wert-Literale nicht mitgezählt“ sagen, zählen Struktur-Literale also mit. Hier ist das erste Argument ein Struktur-Literal, das zweite ein Wert-Literal: Fassung B stellt die Aufrufe um und macht aus der 10 eine 100, und jeder Aufruf findet den mit seiner Kapazität:

```fuga clean value=-9,-18,-28,398,498
(defrecord Teil (x Int))
(defop teile [(n Int) (d Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (* d (count ps))))
(- (teile 2 1) (teile 5 10))
;; === swap 3
(defrecord Teil (x Int))
(defop teile [(n Int) (d Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (* d (count ps))))
(- (teile 5 100) (teile 2 1))
```

Ändert der Swap ein Struktur-Literal, ist die Form nicht mehr unverändert, und es bleibt die Reihenfolge der übrigen. Das `let` mit `range 10` findet seines, das mit `range 2` das, das übrig ist, und zählt von 3 weiter:

```fuga clean value=-9,-18,-27,35,43
(- (let [n (+ (prev n 0) (count (range 1)))] n)
   (let [n (+ (prev n 0) (count (range 10)))] n))
;; === swap 3
(- (let [n (+ (prev n 0) (count (range 10)))] n)
   (let [n (+ (prev n 0) (count (range 2)))] n))
```
