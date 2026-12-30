---
type: rule
id: SWAP-72
title: "Zwei Werte, die zugleich gerechnet wurden"
status: decided
decisions:
  - "[[ADR-0183]]"
---
# SWAP-72 Zwei Werte, die zugleich gerechnet wurden

> Kommen für eine Zelle der neuen Fassung mehrere der alten in Frage, die zugleich zuletzt gerechnet wurden, geht der Wert der Zelle über, für die ein Zuordnungshinweis selbst diesen Platz nennt, vor dem einer, die dort nur den Wert des Genannten hält; sonst der Wert derer, die in der alten Fassung am weitesten hinten steht.

[[SWAP-67]] sagt, dass der zuletzt gerechnete Wert übergeht, und lässt offen, was gilt, wenn zwei im selben Tick gerechnet wurden. Dazu kommt es nur mit zwei Zuordnungshinweisen, die einander widersprechen; ein Editor, der gruppiert oder umbenennt, schreibt sie nicht. Hier sagt der erste, `v` sei jetzt `r` in `f`, und der Draht `v` um den Aufruf hält genau dessen Wert ([[SWAP-51]]). Der zweite sagt, `e` heiße jetzt `v`. Beim Swap hält das alte `v` die 4 und `e` die 20. Der zweite Hinweis nennt den Platz selbst, und `(prev v 0)` gibt in Tick 3 die 20:

```fuga clean value=[0|0],[2|10],[20|0],[6|30]
(let [t (+ (prev t 0) 1) v (* 2 t) e (* 10 t)]
  [(prev v 0) (prev e 0)])
;; === swap 2 confirm
(Moved [main v] [main v f r])
(Moved [main e] [main v])
(defop f [(t Int)] -> Int (let [r (* 2 t)] r))
(let [t (+ (prev t 0) 1) v (f t) e (* 10 t)]
  [(prev v 0) (prev e 0)])
```

In welcher Folge die beiden dastehen, ändert daran nichts:

```fuga clean value=[0|0],[2|10],[20|0],[6|30]
(let [t (+ (prev t 0) 1) e (* 10 t) v (* 2 t)]
  [(prev v 0) (prev e 0)])
;; === swap 2 confirm
(Moved [main v] [main v f r])
(Moved [main e] [main v])
(defop f [(t Int)] -> Int (let [r (* 2 t)] r))
(let [t (+ (prev t 0) 1) v (f t) e (* 10 t)]
  [(prev v 0) (prev e 0)])
```

Ebenso, wo die andere Zelle ohne den zweiten Hinweis selbst an den Platz ginge. `c` heißt jetzt `e`, und beide enthalten ein `q`; der zweite Hinweis sagt aber, dieses `q` sei das alte `r`. Beim Swap hält `r` die 4 und das alte `q` die 10. Die 4 geht über, auch an `e`, das ihren Wert hat ([[SWAP-51]]), und `e` zählt von ihr weiter:

```fuga clean value=[5|2],[10|4],[5|4],[6|5]
(let [t (+ (prev t 0) 1)
      d (let [r (* 2 t) o (prev r 0)] r)
      c (let [q (* 5 t) o (prev q 0)] q)]
  [c d])
;; === swap 2 confirm
(Moved [main c] [main e])
(Moved [main d r] [main e q])
(let [e (let [q (+ (prev q 0) 1)] q)]
  [e (prev e 0)])
```

Nennen beide Hinweise nur etwas mit demselben Wert, geht der Wert über, der in der alten Fassung weiter hinten steht, hier erst die 20 und dann die 4:

```fuga clean value=[0|0],[2|10],20,6
(let [t (+ (prev t 0) 1) v (* 2 t) e (* 10 t)]
  [(prev v 0) (prev e 0)])
;; === swap 2 confirm
(Moved [main v] [main z f r])
(Moved [main e] [main z f q])
(defop f [(t Int)] -> Int (let [q (* 2 t) r q] r))
(let [t (+ (prev t 0) 1) z (f t)]
  (prev z 0))
```

```fuga clean value=[0|0],[2|10],4,6
(let [t (+ (prev t 0) 1) e (* 10 t) v (* 2 t)]
  [(prev v 0) (prev e 0)])
;; === swap 2 confirm
(Moved [main v] [main z f r])
(Moved [main e] [main z f q])
(defop f [(t Int)] -> Int (let [q (* 2 t) r q] r))
(let [t (+ (prev t 0) 1) z (f t)]
  (prev z 0))
```

## Modell

```python
def goes_over(pairs, when, top):
    """Of the cells of A with their places in B the one for each place: the one computed last (SWAP-67); of several, one
    for which a hint names this place itself, then the one whose expression stands last in A."""
    def rank(pair):
        cell, there = pair
        ends = [value.path for name, value in values_kept(top.a.nodes[site(cell)], top.a) if name == cell[1]]
        return when.get(cell, ()), own_place(cell, top) == there, max(ends, default=site(cell))
    places = {}
    for cell, there in pairs:
        places.setdefault(there, []).append((cell, there))
    return {there: (max(cells, key=rank) if len(cells) > 1 else cells[0])[0] for there, cells in places.items()}
```
