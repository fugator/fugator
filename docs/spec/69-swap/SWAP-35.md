---
type: rule
id: SWAP-35
title: "Struktur in einer der beiden Fassungen genügt"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`texts_of` in [[SWAP-05]]"
---
# SWAP-35 Struktur in einer der beiden Fassungen genügt

> Ein Literal zählt bei der Zuordnung mit, wenn es in der alten oder in der neuen Fassung ein Struktur-Literal ist.

Satz K8 ([[ADR-0150]]), die Antwort auf [[NR-203]]. In der alten Fassung ist `n` der Schritt, in der neuen die Schrittzahl eines `range`, und der Swap stellt die Aufrufe um. Jeder findet den, der Zeichen für Zeichen dasteht wie zuvor: `(zaehl 10)` hält 30, `(zaehl 1)` hält 3:

```fuga clean value=-9,-18,-27,36,45
(defop zaehl [(n Int)] -> Int (let [s (+ (prev s 0) n)] s))
(- (zaehl 1) (zaehl 10))
;; === swap 3
(defop zaehl [(n Int)] -> Int (let [s (+ (prev s 0) (count (range n)))] s))
(- (zaehl 10) (zaehl 1))
```

Zurück ebenso:

```fuga clean value=-9,-18,-27,36,45
(defop zaehl [(n Int)] -> Int (let [s (+ (prev s 0) (count (range n)))] s))
(- (zaehl 1) (zaehl 10))
;; === swap 3
(defop zaehl [(n Int)] -> Int (let [s (+ (prev s 0) n)] s))
(- (zaehl 10) (zaehl 1))
```

Der Preis: Ändert der Swap zugleich die Zahl, die vorher ein Wert war, findet der Aufruf seinen nicht über den Text, sondern über die Reihenfolge der übrigen. `(zaehl 1)` findet sich, `(zaehl 9)` bekommt, was übrig ist, die 30:

```fuga clean value=-9,-18,-27,35,43
(defop zaehl [(n Int)] -> Int (let [s (+ (prev s 0) n)] s))
(- (zaehl 1) (zaehl 10))
;; === swap 3
(defop zaehl [(n Int)] -> Int (let [s (+ (prev s 0) (count (range n)))] s))
(- (zaehl 9) (zaehl 1))
```

Ist es in keiner der beiden Struktur, zählt es wie bisher nicht ([[SWAP-05]]), auch wenn der Körper sich ändert:

```fuga clean value=-9,-18,-27,-18,-9
(defop zaehl [(n Int)] -> Int (let [s (+ (prev s 0) n)] s))
(- (zaehl 1) (zaehl 10))
;; === swap 3
(defop zaehl [(n Int)] -> Int (let [s (+ n (prev s 0))] s))
(- (zaehl 10) (zaehl 1))
```

Struktur bleibt es auch, wenn der Swap den Typ des Parameters ändert. `(zaehl 10)` findet seinen Aufruf und hält 30:

```fuga clean value=-9,-18,-27,32,37
(defop zaehl [(n Int)] -> Int (let [s (+ (prev s 0) (count (range n)))] s))
(- (zaehl 1) (zaehl 10))
;; === swap 3
(defop zaehl [(n Float)] -> Int (let [s (+ (prev s 0) (floor-int (/ n 2.0)))] s))
(- (zaehl 10) (zaehl 1))
```
