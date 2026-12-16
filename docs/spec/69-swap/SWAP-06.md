---
type: rule
id: SWAP-06
title: "Genau eine Instanz an einer Bindung"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 3c"
implementation: "`instances` ([[SWAP-04]]) gibt einer Instanz, die an einer Bindung auf beiden Seiten allein übrig bleibt, die der anderen Seite, auch mit anderem Operator; auch zwischen einem `for-each` und einem Aufruf; dann findet keine Zelle darin einen Platz (`frame` in [[69-swap]])"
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

Der Schritt gilt für die Instanz, die übrig bleibt, nachdem die anderen an der Bindung ihre gefunden haben: `schritte` findet seinen Aufruf, und `alt` ist `neu`:

```fuga clean value=11,22,33,54,75,96
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(defop alt [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(defop neu [(d Int)] -> Int
  (let [n (+ (prev n 0) (* 2 d))] n))
(let [s (+ (schritte 1) (alt 10))] s)
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(defop neu [(d Int)] -> Int
  (let [n (+ (prev n 0) (* 2 d))] n))
(let [s (+ (schritte 1) (neu 10))] s)
```

Bleiben zwei, gilt der Schritt nicht: Beide Zellen gehen verloren, und mit `confirm` beginnen beide neu:

```fuga clean value=11,22,33,11,22,33
(defop f [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(defop g [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(defop h [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(defop j [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [s (+ (f 1) (g 10))] s)
;; === swap 3 confirm
(defop h [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(defop j [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [s (+ (h 1) (j 10))] s)
```

Auch ein `for-each` ist eine Instanz ([[SWAP-04]]). Steht an seiner Stelle in Fassung B ein Aufruf, ist es nach diesem Schritt dieselbe Instanz; ein Element findet in ihr aber keinen Platz, denn sie hat keine Schlüssel ([[SWAP-07]]). Die Zellen gehen verloren, und ohne `confirm` wird der Swap abgelehnt:

```fuga clean value=[1|2],[2|4],[3|6],[4|8]
(defop zaehle [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [s (for-each [x [1 2] :key x]
          (let [c (+ (prev c 0) x)] c))]
  s)
;; === swap 2
(defop zaehle [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [s [(zaehle 1)]]
  s)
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
