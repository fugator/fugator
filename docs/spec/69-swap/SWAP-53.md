---
type: rule
id: SWAP-53
title: "Ein hold-when, um das der Swap ein anderes legt"
status: proposed
decisions:
  - "[[ADR-0150]]"
---
# SWAP-53 Ein hold-when, um das der Swap ein anderes legt

> Ein `hold-when` findet beim Swap an seiner Stelle zuerst das unveränderte, Wert-Literale nicht mitgezählt, dann das nächste der Reihe nach; wie viele andere darum stehen, zählt nicht, und für ein `try` mit `:hold` gilt dasselbe.

Satz N15 ([[ADR-0150]]), Karte zu [[NR-124]]. Ein `hold-when` steht für ein `let` mit einem Namen, den kein Text schreibt ([[REWRITE-03]]). Das innere hält in Tick 3 die 2. Der Swap legt eines darum, das offen ist, und die 2 bleibt stehen:

```fuga clean value=1,2,2,2,2 ticks=5
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 3) t :init 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 9) (hold-when (< t 3) t :init 0) :init 9))
```

Auch wenn das neue erst mit dem Wert des inneren rechnet:

```fuga clean value=1,2,2,102 ticks=4
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 3) t :init 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 9) (+ 100 (hold-when (< t 3) t :init 0)) :init 9))
```

Ist das neue beim Swap schon zu, zeigt es seinen eigenen Startwert:

```fuga clean value=1,2,2,9,9 ticks=5
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 3) t :init 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (hold-when (= t 9) (hold-when (< t 3) t :init 0) :init 9))
```

Nimmt der Swap das äußere weg, behält das innere seinen Wert, und mit der Zelle des äußeren geht nur verloren, was es hielt ([[SWAP-12]]):

```fuga clean value=1,2,2,2 ticks=4
(let [t (+ (prev t 0) 1)
      x (hold-when (< t 9) (hold-when (< t 3) t :init 0) :init 9)]
  x)
;; === swap 3 confirm
(let [t (+ (prev t 0) 1)
      x (hold-when (< t 3) t :init 0)]
  x)
```

Ohne `confirm` lehnt der Swap das ab, und Fassung A rechnet weiter:

```fuga clean value=1,2,2,2 ticks=4
(let [t (+ (prev t 0) 1)
      x (hold-when (< t 9) (hold-when (< t 3) t :init 0) :init 9)]
  x)
;; === swap 3
(let [t (+ (prev t 0) 1)
      x (hold-when (< t 3) t :init 0)]
  (+ x 100))
```

Wert-Literale zählen nicht mit: Hier ändert der Swap die Schwelle des inneren und legt eines darum:

```fuga clean value=1,2,2,2 ticks=4
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 3) t :init 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 9) (hold-when (< t 4) t :init 5) :init 9))
```

Findet keines ein unverändertes, gilt die Reihe von außen nach innen: Das äußere nimmt die 2, und weil es zu ist, zeigt es sie:

```fuga clean value=1,2,2,2 ticks=4
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 3) t :init 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (hold-when (= t 9) (hold-when (> t 9) (+ t 1) :init 0) :init 9))
```

Der Zweig gehört zur Stelle ([[SWAP-09]]). Das unveränderte steht hier in einem anderen; darum nimmt das geänderte im selben Zweig die 2, und das andere beginnt mit seinem Startwert:

```fuga clean value=1,2,2,5 ticks=4
(let [t (+ (prev t 0) 1)]
  (if (< t 4) (hold-when (< t 3) t :init 0) 7))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< t 4) (hold-when (> t 9) t :init 0) (hold-when (< t 3) t :init 5)))
```

Ebenso gehört der Name dazu, an den ein `let` den Wert bindet, und kein anderer aus demselben `let`:

```fuga clean value=1,2,2,2 ticks=4
(let [t (+ (prev t 0) 1)
      x (hold-when (< t 3) t :init 0)]
  x)
;; === swap 3
(let [u 1
      t (+ (prev t 0) 1)
      x (hold-when (< t 9) (hold-when (< t 3) t :init 0) :init 9)]
  x)
```

Hier findet keines ein unverändertes. `a` und `b` behalten trotzdem jedes seinen Wert, auch in der anderen Reihenfolge:

```fuga clean value=[1|10],[2|10],[2|10],[2|10] ticks=4
(let [t (+ (prev t 0) 1)
      a (hold-when (< t 3) t :init 0)
      b (hold-when (< t 2) (* 10 t) :init 0)]
  [a b])
;; === swap 3
(let [t (+ (prev t 0) 1)
      b (hold-when (= t 9) (+ 10 t) :init 0)
      a (hold-when (= t 9) (+ t 1) :init 0)]
  [a b])
```

Ein `try` mit `:hold` steht ebenso für ein `let` mit einem Namen, den kein Text schreibt ([[FAIL-23]]). Das innere hält die 2, und das neue darum zeigt sie:

```fuga clean value=1,2,2,2 ticks=4
(let [t (+ (prev t 0) 1)]
  (try (if (< t 3) t (raise "x")) :hold 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (try (try (if (< t 3) t (raise "x")) :hold 0) :hold 9))
```

Auch hier beginnt das neue mit seinem Vorgabewert, wenn sein Ausdruck sonst nichts liefert:

```fuga clean value=1,2,2,9 ticks=4
(let [t (+ (prev t 0) 1)]
  (try (if (< t 3) t (raise "x")) :hold 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (try (+ (raise "y") (try (if (< t 3) t (raise "x")) :hold 0)) :hold 9))
```

Die beiden Arten zählen sich gegenseitig nicht mit, und keine nimmt, was die andere hält:

```fuga clean value=1,2,2,2 ticks=4
(let [t (+ (prev t 0) 1)]
  (try (if (< t 3) t (raise "x")) :hold 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 9) (try (if (< t 3) t (raise "x")) :hold 0) :init 9))
```

```fuga clean value=1,2,2,7 ticks=4
(let [t (+ (prev t 0) 1)]
  (hold-when (< t 3) t :init 0))
;; === swap 3 confirm
(let [t (+ (prev t 0) 1)]
  (try (if (< t 3) t (raise "x")) :hold 7))
```

Was sonst in einem `hold-when` Zustand hat, findet sich wie bisher ([[SWAP-08]] bis [[SWAP-10]]):

```fuga clean value=1,2,3,4 ticks=4
(let [x (let [n (+ (prev n 0) 1)] n)]
  x)
;; === swap 3
(let [x (hold-when true (let [n (+ (prev n 0) 1)] n) :init 0)]
  x)
```

## Modell

`seen_at` sagt, wo ein `hold-when` steht, ohne die anderen darum mitzuzählen: die Zweige, die der Text zeigt, und die äußerste Bindung, die er nennt. `held_pairs` ordnet danach zu wie [[SWAP-19]]. Was dort keines findet, sucht `binder` über Stelle und Namen wie bei jeder Zelle ([[SWAP-10]]).

```python
def ending(name):
    """Which of HELD ends the name a hold-when or a try with :hold gives its cell; None for a name the text writes."""
    return next((held for held in HELD if name.endswith(held)), None)


def holds(node):
    """The name of the cell of a hold-when or a try with :hold, given as the let it stands for (REWRITE-03, FAIL-23); None
    for another form."""
    names = let_parts(node)[0] if head_of(node) == 'let' and let_parts(node) else ()
    return next((n.text for n in names if ending(n.text)), None)


def seen_at(s):
    """The Stelle of a form with none of the hold-when and try around it: the branches the text shows, and the outermost binding
    it names."""
    chain, labels, bound = s.around + (s,), (), None
    for k, (around, q) in enumerate(zip(chain, chain[1:])):
        if q.role == 'branch' and not (k and holds(chain[k - 1].node) and around.role == 'value'):
            labels += q.labels[len(around.labels):]
        if q.role == 'value' and bound is None and not holds(around.node):
            names, values, _ = let_parts(around.node)
            bound = labels, next(n.text for n, v in zip(names, values) if v is q.node)
    return labels, bound


def held_pairs(p):
    """The hold-when or try with :hold of B that takes over what one of A holds, by their spots."""
    old, new = ([((ending(holds(s.node)), *seen_at(s)), s) for s in body.spots if holds(s.node)] for body in (p.old, p.new))
    return {x[1]: y[1] for x, y in mated(p, old, new, lambda x, pairs: ()).items()}
```
