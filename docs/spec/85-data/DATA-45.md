---
type: rule
id: DATA-45
title: "Der Name einer Bindung, die ein Paar zerlegt"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`labels_of` in [[RAND-02]], `stelle` in [[69-swap]]; `one_names` in [[DATA-04]] gibt der Bindung den Namen"
---
# DATA-45 Der Name einer Bindung, die ein Paar zerlegt

> Eine Bindung, die ein Paar zerlegt, heißt in der Aufrufstelle und beim Swap nach beiden Namen zusammen, so wie ihr Vektor sie schreibt.

Satz K5 ([[ADR-0150]]), die Antwort auf [[NR-120]]. Sie heißt also `[a b]`, mit einem Leerzeichen dazwischen, auch wo einer der beiden `_` ist ([[DATA-04]]):

```pycon
>>> site_texts('(let [[a b] (pair (random 1) 2) c (random 1)] a)')
[(1, '/main/[a b]#0'), (1, '/main/c#0')]
>>> site_texts('(let [[_ b] (pair (random 1) 2)] b)')
[(1, '/main/[_ b]#0')]
```

```fuga clean value=true
(let [[a b] (pair (random 0.0 1.0) 2.0)]
  (and (<= 0.0 a) (= b 2.0)))
```

Zwei Bindungen mit demselben Namen zählen ihre Aufrufe zusammen ([[RAND-02]]); das geht nur, wo keiner von beiden etwas bindet:

```pycon
>>> site_texts('(let [[_ _] (pair (random 1) 2) [_ _] (pair (random 1) 2)] 1)')
[(1, '/main/[_ _]#0'), (1, '/main/[_ _]#1')]
```

Wer einen der beiden Namen ändert, ändert den Namen der Bindung und damit die Zufallszahl, wie bei einer Bindung mit einem Namen:

```fuga clean value=false
(let [x (let [[a b] (pair (random 1) 2)] a)
      y (let [[a c] (pair (random 1) 2)] a)]
  (= x y))
```

Beim Swap ist die Bindung ein Teil der Stelle ([[SWAP-08]]). Tauschen die beiden hier ihre Plätze, zählt jede Zelle unter ihrem Namen weiter:

```fuga clean value=11,22,27,36
(let [[a _] (pair (let [n (+ (prev n 0) 1)] n) 0)
      [b _] (pair (let [n (+ (prev n 0) 10)] n) 0)]
  (+ a b))
;; === swap 2
(let [[b _] (pair (let [n (+ (prev n 0) 10)] n) 0)
      [a _] (pair (let [n (+ (prev n 0) 1)] n) 0)]
  (- b a))
```
