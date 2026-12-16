---
type: rule
id: SWAP-04
title: "Gleiche Bindung und gleicher Operator"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 3a"
---
# SWAP-04 Gleiche Bindung und gleicher Operator

> Instanzen von Operatoren mit Zustand, von außen nach innen: (a) gleiche Bindung und gleicher Operator.

Aus Schritt 3a ([[ADR-0074]], Satz N35); N2 bis N5 im Dokument des Pakets zählen die Schritte. Eine Instanz ist ein Aufruf eines `defop`, dessen Körper Zustand hat ([[DEFOP-08]]), und jedes `for-each` ([[SWAP-07]]). Z7, *Operator mit Zustand an seiner Bindung*: Der Körper von `schritte` ändert sich, der Aufruf an `s` bleibt, und `n` zählt weiter:

```fuga clean value=1,2,3,5,7,9
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [s (schritte 1)] s)
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) (* 2 d))] n))
(let [s (schritte 1)] s)
```

Im Körper einer Instanz gelten dieselben Schritte, für eine Instanz in einer Instanz von außen nach innen:

```fuga clean value=1,2,3,5,7,9
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(defop aussen [(d Int)] -> Int
  (let [s (schritte d)] s))
(let [a (aussen 1)] a)
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(defop aussen [(d Int)] -> Int
  (let [s (schritte (* 2 d))] s))
(let [a (aussen 1)] a)
```

## Modell

`instances` ordnet die Instanzen eines Körpers zu: je Bindung, die der Swap wiederfindet ([[SWAP-08]]), und je Operator erst über den unveränderten Aufruf ([[SWAP-05]]), dann über die Reihenfolge der übrigen; bleibt an einer Bindung auf beiden Seiten genau eine übrig, ist es dieselbe ([[SWAP-06]]). Eine Instanz ohne Bindung gehört zur Bindung `None`.

```python
def instances(p):
    """Each instance of A that the swap finds in B, by its place in A."""
    ia = [(bound and found(bound, p), op, node) for bound, op, node in operators(p.a, p.ra)]
    ib = operators(p.b, p.rb)
    pairs = {}
    for bound in {x[0] for x in ia}:
        ga, gb = [x for x in ia if x[0] == bound], [x for x in ib if x[0] == bound]
        for op in {x[1] for x in ga}:
            ca, cb = [x[2] for x in ga if x[1] == op], [x[2] for x in gb if x[1] == op]
            for n in ca:
                same = [m for m in cb if masked(m) == masked(n)]
                if len(same) == 1 and [masked(m) for m in ca].count(masked(n)) == 1:
                    pairs[n.path] = same[0]
            rest = [m for m in cb if all(m is not v for v in pairs.values())]
            pairs.update(zip([n.path for n in ca if n.path not in pairs], rest))
        left_a = [x for x in ga if x[2].path not in pairs]
        left_b = [x for x in gb if all(x[2] is not v for v in pairs.values())]
        if bound is not None and len(left_a) == len(left_b) == 1 and 'for-each' not in (left_a[0][1], left_b[0][1]):
            pairs[left_a[0][2].path] = left_b[0][2]
    return pairs
```
