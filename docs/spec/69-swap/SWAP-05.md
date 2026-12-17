---
type: rule
id: SWAP-05
title: "Erst der unveränderte Aufruf, dann die Reihenfolge"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 3b"
---
# SWAP-05 Erst der unveränderte Aufruf, dann die Reihenfolge

> (b) Unterscheidet sie nur eine Nummer (mehrere gleiche an einer Bindung, oder Aufrufe ohne Bindung): erst über den unveränderten Aufruf, Wert-Literale nicht mitgezählt, dann über die Reihenfolge der übrigen.

Aus Schritt 3b ([[ADR-0074]], Satz N36). Z7, *Zwei Aufrufe ohne Bindung*: Fassung B vertauscht die Aufrufe. Literale zählen nicht, also unterscheidet der Aufruf die beiden nicht, und es zählt die Reihenfolge: Der erste Aufruf in B bekommt die Zelle des ersten in A. Weil `+` die Summe nicht ändert, sieht man es hier nicht:

```fuga clean value=11,22,33,44,55,66
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(+ (schritte 1) (schritte 10))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(+ (schritte 10) (schritte 1))
```

Mit `-` sieht man es: Der erste Aufruf `(schritte 10)` hält nach dem Swap die 3 des ersten in A und zählt von dort in Schritten von 10, der zweite die 30:

```fuga clean value=-9,-18,-27,-18,-9,0
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (schritte 1) (schritte 10))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (schritte 10) (schritte 1))
```

Unterscheidet ein Name die Aufrufe, findet jeder seinen unveränderten Aufruf wieder, auch in anderer Reihenfolge: `(schritte k)` hält 30, `(schritte 1)` hält 3:

```fuga clean value=9,18,27,-36,-45,-54
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [k 10]
  (- (schritte k) (schritte 1)))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [k 10]
  (- (schritte 1) (schritte k)))
```

Erst danach gilt die Reihenfolge, unter denen, die übrig sind: `(schritte k)` findet seinen Aufruf, `(schritte 1)` und `(schritte 2)` sehen gleich aus, und der erste übrige in B bekommt die Zelle des ersten übrigen in A:

```fuga clean value=979,1958,2937,3906,4869,5832
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [k 1000]
  (- (schritte k) (+ (schritte 1) (* 10 (schritte 2)))))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [k 1000]
  (- (+ (schritte 3) (schritte k)) (* 10 (schritte 4))))
```

Wert-Literale sind Zahlen, Bools und Strings. Hier unterscheidet jeden Aufruf ein anderer Name, und jeder findet seinen wieder, obwohl Fassung B die Reihenfolge umkehrt und Literale jeder Art ändert:

```fuga clean value=-1910,-3820,-5730,-300074,-300124,-300174
(defop s [(d Int) (an Bool) (w String)] -> Int
  (let [n (+ (prev n 0) (if an d 0))] n))
(let [k 100 b true v "a"]
  (- (s k true "a") (+ (* 10 (s 1 b "a")) (* 1000 (s 2 true v)))))
;; === swap 3
(defop s [(d Int) (an Bool) (w String)] -> Int
  (let [n (+ (prev n 0) (if an d 0))] n))
(let [k 100 b true v "a"]
  (- (s 3 false v) (+ (* 10 (s 5 b "c")) (* 1000 (s k false "c")))))
```

Ändert Fassung B beide Literale, sehen beide Aufrufe gleich aus, und es gilt die Reihenfolge. Die erste Instanz zählt von 1 weiter, die zweite von 10:

```fuga clean value=11,22,33,46,59,72
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(+ (schritte 1) (schritte 10))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(+ (schritte 2) (schritte 11))
```

## Modell

```python
def masked(node):
    """A call as the swap compares it: each literal of a value left out."""
    if isinstance(node, Seq):
        return node.open, tuple(masked(n) for n in node.items)
    return '_' if is_number(node) or is_string(node) or is_bool(node) else node.text
```
