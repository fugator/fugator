---
type: rule
id: SWAP-23
title: "Ein Ausdruck an `_`"
status: decided
decisions:
  - "[[ADR-0108]]"
implementation: "`walk` ([[69-swap]]) gibt einem Ausdruck an `_` die Bindung um das `let`, keine eigene"
---
# SWAP-23 Ein Ausdruck an `_`

> Ein Ausdruck an `_` gibt der Stelle kein Segment.

Aus P2 ([[ADR-0108]]); der Satz beantwortet [[NR-42]] mit Antwort C. `_` bindet nichts ([[LET-09]]); die Stelle nennt einen Ausdruck dort, als stünde er ohne Bindung da, wie die Aufrufstelle ([[RAND-02]]). Was dadurch an dieselbe Stelle fällt, ordnet [[SWAP-19]].

Zwei Zellen `n` an zwei `_`; der Swap ändert den Wert des `let`, und beide finden ihre:

```fuga clean value=2,2,3,3
(let [_ (let [n (+ (prev n 0) 1)] n)
      _ (let [n (+ (prev n 0) 2)] n)]
  2)
;; === swap 2
(let [_ (let [n (+ (prev n 0) 1)] n)
      _ (let [n (+ (prev n 0) 2)] n)]
  3)
```

Eine Zelle unter `_` und eine ohne Bindung darum heißen gleich. SWAP-19 ordnet beide, und die zweite zählt nach dem Swap in Zwanzigerschritten:

```fuga clean value=10,20,40,60
(let [_ (let [n (+ (prev n 0) 1)] n)]
  (let [n (+ (prev n 0) 10)] n))
;; === swap 2
(let [_ (let [n (+ (prev n 0) 1)] n)]
  (let [n (+ (prev n 0) 20)] n))
```

Eine Schleife unter `_`; der Swap ändert, was sie sendet (FP-14 aus `28-ledraum`):

```fuga clean value=1,2,3,4 effects=1->wand;2->wand;3->wand,2->wand;4->wand;6->wand,6->wand;12->wand;18->wand,8->wand;16->wand;24->wand
(let [n (+ (prev n 0) 1)
      _ (for-each [w [1 2 3]] (send (* w n) -> wand))]
  n)
;; === swap 2
(let [n (+ (prev n 0) 1)
      _ (for-each [w [1 2 3]] (send (* w (* 2 n)) -> wand))]
  n)
```

Jede Wand zählt ihre Summe in einer Zelle `g`, und der Swap stellt eine zweite Schleife unter `_` davor, auch mit `g`. Über den Text findet die Schleife der Wände ihre, und ihre Zellen zählen weiter: 3, 6, 9; das Band beginnt neu (FP-15):

```fuga clean value=1,2,3,4 effects=1->wand;2->wand;3->wand,2->wand;4->wand;6->wand,10->band;20->band;3->wand;6->wand;9->wand,20->band;40->band;4->wand;8->wand;12->wand
(let [n (+ (prev n 0) 1)
      _ (for-each [w [1 2 3]] (let [g (+ (prev g 0) w)] (send g -> wand)))]
  n)
;; === swap 2
(let [n (+ (prev n 0) 1)
      _ (for-each [s [10 20]] (let [g (+ (prev g 0) s)] (send g -> band)))
      _ (for-each [w [1 2 3]] (let [g (+ (prev g 0) w)] (send g -> wand)))]
  n)
```
