---
type: rule
id: SWAP-45
title: "Ein Zuordnungshinweis ohne Wirkung"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`add_hint` ([[69-swap]]) sagt, warum ein Zuordnungshinweis keine Wirkung hat"
---
# SWAP-45 Ein Zuordnungshinweis ohne Wirkung

> Nennt eine der beiden Stellen im Text ihrer Fassung nichts, mehreres oder etwas, das ein Zuordnungshinweis davor schon nennt, oder passen beide nicht zusammen, hat der Zuordnungshinweis keine Wirkung.

Satz 15 ([[ADR-0144]]). Dass `check` davor warnt, sagt [[SWAP-52]]. Ein Tippfehler, `tack` für `takt`: Der Swap ordnet zu, als stünde das `Moved` nicht da, und wird abgelehnt:

```fuga finding=W-SWAP-01@3 value=1,2,3,4
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main t] [main tack])
(let [takt (+ (prev takt 0) 10)] takt)
```

Richtig geschrieben wirkt er:

```fuga clean value=1,2,12,22
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 10)] takt)
```

Was die Namen auch ohne ihn finden, bleibt gefunden:

```fuga finding=W-SWAP-01@3 value=1,2,12,22
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main u] [main t])
(let [t (+ (prev t 0) 10)] t)
```

Zwei für dieselbe Zelle: Der erste gilt.

```fuga finding=W-SWAP-01@4 value=1,2,12,22
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main t] [main a])
(Moved [main t] [main b])
(let [a (+ (prev a 0) 10)
      b 0]
  (+ a b))
```

Ebenso zwei für denselben `defop`. `zaehler` ist `summe` und nicht auch `doppelt`:

```fuga finding=W-SWAP-01@5 value=1,2,12,22
(defop zaehler [(x Int)] -> Int (let [n (+ (prev n 0) x)] n))
(zaehler 1)
;; === swap 2
(Moved [zaehler] [summe])
(Moved [zaehler] [doppelt])
(defop summe [(x Int)] -> Int (let [n (+ (prev n 0) (* 10 x))] n))
(defop doppelt [(x Int)] -> Int (* 2 x))
(+ (summe 1) (doppelt 0))
```

Zwei Stellen nennen auch dann dieselbe Zelle, wenn eine über den Aufruf geht und die andere im `defop` beginnt. Sonst fielen hier in `a` zwei Zellen auf eine, und eine Zahl verschwände:

```fuga finding=W-SWAP-01@8 value=1111,2222,13333,14444
(defop z [(s Int)] -> Int
  (let [n (+ (prev n 0) s)
        o (+ (prev o 0) (* 100 s))]
    (+ n o)))
(let [a (z 1) b (z 10)] (+ a b))
;; === swap 2
(Moved [z n] [z m])
(Moved [main a z o] [main a z m])
(defop z [(s Int)] -> Int
  (let [m (+ (prev m 0) s)
        o (+ (prev o 0) (* 100 s))]
    (+ m o)))
(let [a (z 1) b (z 10)] (+ a b 10000))
```

Auch durch zwei Aufrufe:

```fuga finding=W-SWAP-01@6 value=1,2,112,122
(defop z [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(defop y [(s Int)] -> Int (z s))
(let [a (y 1)] a)
;; === swap 2
(Moved [z n] [z m])
(Moved [main a y z n] [main a y z k])
(defop z [(s Int)] -> Int
  (let [m (+ (prev m 0) (* 10 s))
        k 100]
    (+ m k)))
(defop y [(s Int)] -> Int (z s))
(let [a (y 1)] a)
```

Ebenso jedes Element und eines davon:

```fuga finding=W-SWAP-01@7 value=[101|202],[202|404],[1303|1606]
(for-each [x [1 2] :key x]
  (let [n (+ (prev n 0) x)
        o (+ (prev o 0) (* 100 x))]
    (+ n o)))
;; === swap 2
(Moved [main for-each n] [main for-each m])
(Moved [main for-each (key 1) o] [main for-each (key 1) m])
(for-each [x [1 2] :key x]
  (let [m (+ (prev m 0) x)
        o (+ (prev o 0) (* 100 x))]
    (+ m o 1000)))
```

Nicht zusammen passen eine Island und ein `defop`:

```fuga finding=W-SWAP-01@5 value=0,1,2,3
(defisland a :tick 60 :out [(p Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> p)))
(port a p)
;; === swap 2
(Moved [a n] [f n])
(defop f [] -> Int (let [n (+ (prev n 0) 1)] n))
(defisland a :tick 60 :out [(p Int :init 0)]
  (send (f) -> p))
(port a p)
```

Ebenso wenig eine Zelle, die jedes Element hat, und eine, die es einmal gibt:

```fuga finding=W-SWAP-01@3 value=[1|2],[2|4],[3|6]
(for-each [x [1 2]] (let [n (+ (prev n 0) x)] n))
;; === swap 2
(Moved [main for-each n] [main n])
(let [n (+ (prev n 0) 1)] [n n])
```

Passen beide zusammen, kann es trotzdem sein, dass der Swap nichts zuzuordnen findet; dann warnt niemand. `[f n]` und `[g m]` nennen die Zelle in jeder Instanz. Aber die Aufrufe von `f` haben hier keinen Namen, an dem der Swap sieht, welcher Aufruf von `g` welcher war. Es fehlt `(Moved [f] [g])` ([[SWAP-43]]), und der Swap ist abgelehnt:

```fuga clean value=11,22,33,44
(defop f [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(+ (f 1) (f 10))
;; === swap 2
(Moved [f n] [g m])
(defop g [(s Int)] -> Int (let [m (+ (prev m 0) s)] m))
(+ 100 (g 1) (g 10))
```

```fuga clean value=11,22,133,144
(defop f [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(+ (f 1) (f 10))
;; === swap 2
(Moved [f] [g])
(Moved [f n] [g m])
(defop g [(s Int)] -> Int (let [m (+ (prev m 0) s)] m))
(+ 100 (g 1) (g 10))
```

Ebenso, wenn die Stellen zwei Formen verschiedener Art nennen: Ein `prev` ist kein `every-when`, und was es hielt, geht verloren:

```fuga finding=W-ZUSTAND-03@2 value=1,3,5,7
(let [t (+ (prev t 0) 1)]
  (+ t (prev t 0) (prev (* 0 t) 0)))
;; === swap 2
(Moved [main (prev 2)] [main every-when])
(let [t (+ (prev t 0) 1)]
  (+ 100 t (prev t 0) (every-when (= t 1) 0)))
```
