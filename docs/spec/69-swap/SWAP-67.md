---
type: rule
id: SWAP-67
title: "Der zuletzt gerechnete Wert"
status: proposed
decisions:
  - "[[ADR-0167]]"
implementation: "`swap` in [[69-swap]]; wann ein Tick eine Zelle zuletzt gerechnet hat, schreibt `Turn.leave` in [[61-ports]] auf"
---
# SWAP-67 Der zuletzt gerechnete Wert

> Kommen für eine Zelle der neuen Fassung mehrere der alten in Frage und halten sie Verschiedenes, geht der Wert über, der zuletzt gerechnet wurde.

Der Satz aus [[ADR-0167]]; er beantwortet [[NR-208]]. Mehrere Zellen kommen in Frage, wo ein Zuordnungshinweis einen Aufruf auflöst: Jeder Eingang hatte sein eigenes Gedächtnis, und der Draht, der an seine Stelle tritt, hat eines ([[SWAP-56]]). Rechnen alle in jedem Tick, halten sie dasselbe. Verschiedenes halten sie, wo ein Aufruf aussetzt.

`g` sagt, um wie viel `a` seit dem letzten Mal gewachsen ist. Das erste Element ruft es nur in Tick 1 auf, das zweite in jedem. Nach Tick 4 löst der Editor `g` auf; der Eingang im ersten Element hält noch die 2 aus Tick 1, der im zweiten die 8 aus Tick 4. Die 8 geht über, und Tick 5 gibt dasselbe wie ohne Swap:

```fuga clean value=[2|2],[0|2],[0|2],[0|2],[0|2],[0|2] ticks=6
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (or (= x 2) (< t 2)) (g a) 0)))
;; === swap 4
(Moved [main for-each (then) g d] [main for-each (then) d])
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (or (= x 2) (< t 2)) (let [d (- a (prev a 0))] d) 0)))
```

Es zählt die Zeit und nicht die Reihenfolge der Elemente. Setzt das zweite aus, gilt der Wert des ersten:

```fuga clean value=[2|2],[2|0],[2|0],[2|0],[2|0],[2|0] ticks=6
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (or (= x 1) (< t 2)) (g a) 0)))
;; === swap 4
(Moved [main for-each (then) g d] [main for-each (then) d])
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (or (= x 1) (< t 2)) (let [d (- a (prev a 0))] d) 0)))
```

Hat im letzten Tick keiner gerechnet, gilt der jüngste davor. Hier rechnet das erste Element in Tick 1 und 4, das zweite in Tick 1, 2 und 5. Beim Swap nach Tick 3 geht die 4 aus Tick 2 über. In Tick 4 ist `a` 8, und das erste Element gibt 4. Ohne den Swap gäbe es 6, denn es hatte sich die 2 aus Tick 1 gemerkt; nach dem Auflösen gibt es nur noch das eine Gedächtnis:

```fuga clean value=[2|2],[0|2],[0|0],[4|0],[0|2],[0|0] ticks=6
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (or (<= t x) (= t (+ x 3))) (g a) 0)))
;; === swap 3
(Moved [main for-each (then) g d] [main for-each (then) d])
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (or (<= t x) (= t (+ x 3))) (let [d (- a (prev a 0))] d) 0)))
```

Wann ein Wert gerechnet wurde, geht mit ihm über den Swap. Der erste Swap hier ändert nur eine Zahl, und in Tick 4 rechnet keines der Elemente. Beim zweiten Swap ist die 4 aus Tick 2 immer noch der jüngste Wert, und in Tick 5 gibt das zweite Element 10 − 4:

```fuga clean value=[2|2],[0|2],[0|0],[7|7],[7|6],[7|7] ticks=6
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (or (<= t x) (and (= x 2) (= t 5))) (g a) 0)))
;; === swap 3
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (or (<= t x) (and (= x 2) (= t 5))) (g a) 7)))
;; === swap 4
(Moved [main for-each (then) g d] [main for-each (then) d])
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (or (<= t x) (and (= x 2) (= t 5))) (let [d (- a (prev a 0))] d) 7)))
```

Ebenso über einen Neustart, nach dem eine Island weiterrechnet ([[STORE-22]]). Vor dem Neustart hat das erste Element als letztes gerechnet, in Tick 4 mit 8, und das zweite gibt danach 10 − 8. `main` liest es einen Tick später, und nach dem Neustart zuerst den Anfangswert des Ports:

```fuga clean value=[0|0],[2|2],[0|2],[0|0],[0|0],[0|2],[0|0]
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(defisland logik :tick 60 :resume true :out [(xs (List Int) :init [0 0])]
  (let [t (+ (prev t 0) 1) a (* 2 t)]
    (send (for-each [x [1 2]] (if (or (<= t x) (= t (+ x 3))) (g a) 0)) -> xs)))
(port logik xs)
;; === restart 4
(Moved [logik for-each (then) g d] [logik for-each (then) d])
(defisland logik :tick 60 :resume true :out [(xs (List Int) :init [0 0])]
  (let [t (+ (prev t 0) 1) a (* 2 t)]
    (send (for-each [x [1 2]] (if (or (<= t x) (= t (+ x 3))) (let [d (- a (prev a 0))] d) 0)) -> xs)))
(port logik xs)
```

Auch hier zählt die Zeit und nicht die Reihenfolge. Stehen die Elemente andersherum, hat vor dem Neustart das zweite als letztes gerechnet, in Tick 4 mit 8, und das erste gibt danach 10 − 8. Mit der 4 aus seinem eigenen letzten Mal gäbe es 6:

```fuga clean value=[0|0],[2|2],[2|0],[0|0],[0|0],[2|0],[0|0]
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(defisland logik :tick 60 :resume true :out [(xs (List Int) :init [0 0])]
  (let [t (+ (prev t 0) 1) a (* 2 t)]
    (send (for-each [x [2 1]] (if (or (<= t x) (= t (+ x 3))) (g a) 0)) -> xs)))
(port logik xs)
;; === restart 4
(Moved [logik for-each (then) g d] [logik for-each (then) d])
(defisland logik :tick 60 :resume true :out [(xs (List Int) :init [0 0])]
  (let [t (+ (prev t 0) 1) a (* 2 t)]
    (send (for-each [x [2 1]] (if (or (<= t x) (= t (+ x 3))) (let [d (- a (prev a 0))] d) 0)) -> xs)))
(port logik xs)
```

Es zählt die Zeit der Show, nicht die Nummer des Ticks, denn mit einem anderen `:tick` zählen die Ticks einer Island anders. Hier läuft `logik` nach Tick 5 nur noch halb so oft. Das erste Element rechnet zuletzt im fünften Tick von `logik`, das zweite danach im sechsten, dessen Nummer kleiner ist. Beim zweiten Swap geht dessen 12 über, und der siebte gibt 14 − 12:

```fuga clean value=[0|0],[2|2],[2|0],[2|0],[2|0],[2|0],[2|0],[0|10],[0|10],[0|2],[0|2]
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(defisland logik :tick 60 :out [(xs (List Int) :init [0 0])]
  (let [t (+ (prev t 0) 1) a (* 2 t)]
    (send (for-each [x [1 2]] (if (if (= x 1) (<= t 5) (or (= t 1) (<= 6 t))) (g a) 0)) -> xs)))
(port logik xs)
;; === swap 5
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(defisland logik :tick 30 :out [(xs (List Int) :init [0 0])]
  (let [t (+ (prev t 0) 1) a (* 2 t)]
    (send (for-each [x [1 2]] (if (if (= x 1) (<= t 5) (or (= t 1) (<= 6 t))) (g a) 0)) -> xs)))
(port logik xs)
;; === swap 8
(Moved [logik for-each (then) g d] [logik for-each (then) d])
(defisland logik :tick 30 :out [(xs (List Int) :init [0 0])]
  (let [t (+ (prev t 0) 1) a (* 2 t)]
    (send (for-each [x [1 2]] (if (if (= x 1) (<= t 5) (or (= t 1) (<= 6 t))) (let [d (- a (prev a 0))] d) 0)) -> xs)))
(port logik xs)
```

Bei Klang beginnen die Samples eines Blocks zusammen ([[ISLAND-22]]), und doch rechnet eines nach dem anderen. Hier hat ein Block zwei. Das zweite Element ruft `g` nur im ersten Sample jedes Blocks auf, das erste in beiden, und `main` sieht in jedem Tick, was das erste Sample gesendet hat. Beim Swap nach Tick 3 hält das erste Element die 12 aus dem sechsten Sample, das zweite die 10 aus dem fünften. Die 12 geht über, und das siebte gibt 14 − 12. Das zweite Element gäbe ohne den Swap weiter 4, denn es setzt in jedem zweiten Sample aus:

```fuga clean value=[0|0],[2|2],[2|4],[2|4],[2|2],[2|2] ticks=6
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(defisland logik :tick 120 :block 2 :out [(xs (List Int) :init [0 0])]
  (let [t (+ (prev t 0) 1) a (* 2 t) vorn (= (mod t 2) 1)
        ds (for-each [x [1 2]] (if (or (= x 1) vorn) (g a) 0))]
    (when vorn (send ds -> xs))))
(port logik xs)
;; === swap 3
(Moved [logik ds for-each (then) g d] [logik ds for-each (then) d])
(defisland logik :tick 120 :block 2 :out [(xs (List Int) :init [0 0])]
  (let [t (+ (prev t 0) 1) a (* 2 t) vorn (= (mod t 2) 1)
        ds (for-each [x [1 2]] (if (or (= x 1) vorn) (let [d (- a (prev a 0))] d) 0))]
    (when vorn (send ds -> xs))))
(port logik xs)
```

Das gilt auch, wo ein Zuordnungshinweis den Platz selbst nennt; erst unter Werten, die zugleich gerechnet wurden, geht seiner vor ([[SWAP-72]]). Hier sagt der erste, `x` heiße jetzt `p`, und der zweite, `k` stehe jetzt in `p` und gebe dort dessen Wert ([[SWAP-51]]). `x` hat zuletzt in Tick 2 gerechnet und hält die 20, `k` in Tick 3 und hält die 9. Die 9 geht über:

```fuga clean value=[10|0],[30|3],[0|6],[9|4],[20|5]
(let [t (+ (prev t 0) 1)
      u (if (< t 3) (let [x (* 10 t)] (+ x (prev x 0))) 0)
      k (* 3 t)]
  [u (prev k 0)])
;; === swap 3 confirm
(Moved [main u (then) x] [main p])
(Moved [main k] [main p k])
(let [t (+ (prev t 0) 1)
      p (let [k (* 5 t) o (prev k 0)] k)]
  [(prev p 0) t])
```
