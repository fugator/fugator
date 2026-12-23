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

Wert-Literale sind Zahlen, Bools und Strings, die keine Struktur sind ([[SWAP-24]], [[SWAP-27]]). Hier unterscheidet jeden Aufruf ein anderer Name, und jeder findet seinen wieder, obwohl Fassung B die Reihenfolge umkehrt und Literale jeder Art ändert:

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

Sehen mehrere Aufrufe gleich aus, ordnet sie zuerst die Reihenfolge unter ihnen, dann kommen die übrigen. Fassung B stellt `(schritte k)` vor die beiden; es beginnt neu, und sie zählen weiter ([[ADR-0108]]):

```fuga clean value=-9,-18,-27,-44,-55,-66
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (schritte 1) (schritte 10))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [k 0]
  (- (schritte k) (+ (schritte 1) (schritte 10))))
```

## Modell

`assigned` führt die Schritte einer Zuordnung aus, für Instanzen ([[SWAP-04]]) wie für Formen ([[SWAP-19]]): In jedem Schritt findet, was auf beiden Seiten denselben Schlüssel hat, einander, der Reihe nach oder nur, wo es auf jeder Seite genau eines ist. `by_text` gibt die Schritte für das, was sonst nur eine Nummer unterscheidet: erst der unveränderte Aufruf, dann die Reihenfolge, beides zuerst unter dem, was in derselben Form steht ([[SWAP-20]]).

```python
def masked(node, side):
    """A call as the swap compares it: each literal of a value left out, one of structure not (SWAP-24)."""
    if isinstance(node, Seq):
        return node.open, tuple(masked(n, side) for n in node.items)
    return '_' if (is_number(node) or is_string(node) or is_bool(node)) and node.path not in side.fixed else node.text


def assigned(xs, ys, steps):
    """Pairs of A and B: in each step, what has the same key on both sides, in order; under `one` only where each side has
    exactly one with this key. A key may ask for the pairs found before, so after new pairs the first step comes again;
    a key that is false pairs nothing."""
    pairs, step = {}, 0
    while step < len(steps):
        key, one = steps[step]
        old = [(key(x, pairs), x) for x in xs if x not in pairs]
        new = [(key(y, pairs), y) for y in ys if y not in pairs.values()]
        before = len(pairs)
        for k in {k for k, x in old if k}:
            ca, cb = ([z for q, z in zs if q == k] for zs in (old, new))
            if not one or len(ca) == len(cb) == 1:
                pairs.update(zip(ca, cb))
        step = 0 if len(pairs) > before else step + 1
    return pairs


def by_text(around, text):
    """The steps for what only a number would tell apart: first what lies in the same form, which `around` gives as B has
    it (SWAP-20), unchanged and then in order; then what is left, unchanged and then in order."""
    return [(lambda x, pairs: (x[0], around(x, pairs), text(x)), False),
            (lambda x, pairs: (x[0], around(x, pairs)), False),
            (lambda x, pairs: (x[0], text(x)), False),
            (lambda x, pairs: x[0], False)]


def matched(p, xs, ys, around, more=()):
    """The pairs by text, then by the steps in `more`. Where the model cannot tell which literals are of structure, it
    must come out the same if all are (box structure)."""
    sides = {id(x): side for zs, side in ((xs, p.a), (ys, p.b)) for x in zs}
    pairs = assigned(xs, ys, by_text(around, lambda x: masked(x[1].node, sides[id(x)])) + list(more))
    if (p.a.unclear or p.b.unclear) and pairs != assigned(xs, ys, by_text(around, lambda x: text_of(x[1].node)) + list(more)):
        raise Unspecified('structure', 'ob ein Literal Struktur ist, das nur mittelbar an einer solchen Stelle steht')
    return pairs
```
