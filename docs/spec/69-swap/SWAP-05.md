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

Aus Schritt 3b ([[ADR-0074]], Satz N36). Z7, *Zwei Aufrufe ohne Bindung*: Fassung B vertauscht die Aufrufe; jeder findet seinen unveränderten Aufruf wieder, und beide zählen weiter:

```fuga clean value=11,22,33,44,55,66
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(+ (schritte 1) (schritte 10))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(+ (schritte 10) (schritte 1))
```

Wert-Literale zählen nicht mit: Ändert Fassung B beide Literale, sehen beide Aufrufe gleich aus, und es gilt die Reihenfolge. Die erste Instanz zählt von 1 weiter, die zweite von 10:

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
    return '_' if is_number(node) or is_string(node) or node.text in ('true', 'false') else node.text
```
