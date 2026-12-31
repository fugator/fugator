---
type: rule
id: EVERY-25
title: "Eine weitergegebene Funktion ist Code des Körpers"
status: proposed
decisions:
  - "[[ADR-0168]]"
implementation: "`code_at`, `is_taken` und `functions_at` in [[69-swap]]; welcher Aufruf einem Parameter die Funktion gibt, sagt `call_around`"
---
# EVERY-25 Eine weitergegebene Funktion ist Code des Körpers

> Eine Funktion, die ein `every-when`-Körper an eine Form weitergibt, die sie aufruft, ruft er auf.

Die Antwort auf #569 ([[ADR-0168]]). Ändert ein Swap sie, ist der Körper darum geändert ([[EVERY-20]]). `fold` ruft die Funktion auf, die es bekommt; ob sie im Körper steht oder dort nur ihr Name, ist dasselbe.

Ein `every-when` zählt auf jedem Schlag die Lautstärken von zwei Kanälen zusammen. Während es läuft, ändert der Swap das Gewicht. Steht die Funktion im `fold`, ist ihr Text der des Körpers, und er läuft in Tick 4:

```fuga clean value=3,3,3,30,30
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] (fn [a x] (+ a x)))))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] (fn [a x] (+ a (* 10 x))))))
```

Hat sie außerhalb einen Namen, ebenso; der neue Wert steht nicht erst beim nächsten Schlag da:

```fuga clean value=3,3,3,30,30
(let [t     (+ (prev t 0) 1)
      summe (fn [a x] (+ a x))]
  (every-when (= t 1) (fold 0 [1 2] summe)))
;; === swap 3
(let [t     (+ (prev t 0) 1)
      summe (fn [a x] (+ a (* 10 x)))]
  (every-when (= t 1) (fold 0 [1 2] summe)))
```

Eine Funktion ist auch ein eigener Operator oder eine Methode, und aufrufen kann sie auch einer, der sie als Parameter bekommt:

```fuga clean value=3,3,3,30,30
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] summe)))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] summe)))
```

```fuga clean value=3,3,3,30,30
(definterface Misch [t] (misch [(a t) (x t)] -> t))
(instance Misch Int (misch [a x] (+ a x)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] misch)))
;; === swap 3
(definterface Misch [t] (misch [(a t) (x t)] -> t))
(instance Misch Int (misch [a x] (+ a (* 10 x))))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] misch)))
```

```fuga clean value=3,3,3,21,21
(defop paar [(f (Fn [Int Int] Int))] -> Int (f 1 2))
(let [t     (+ (prev t 0) 1)
      summe (fn [a x] (+ a x))]
  (every-when (= t 1) (paar summe)))
;; === swap 3
(defop paar [(f (Fn [Int Int] Int))] -> Int (f 1 2))
(let [t     (+ (prev t 0) 1)
      summe (fn [a x] (+ a (* 10 x)))]
  (every-when (= t 1) (paar summe)))
```

Von einer Methode zählt nur die Instanz, die der Aufruf nimmt ([[IFACE-11]]). Der Swap ändert die für `Float`, und der Körper rechnet mit `Int`:

```fuga clean value=3,3,3,3,3
(definterface Misch [t] (misch [(a t) (x t)] -> t))
(instance Misch Int (misch [a x] (+ a x)))
(instance Misch Float (misch [a x] (+ a x)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] misch)))
;; === swap 3
(definterface Misch [t] (misch [(a t) (x t)] -> t))
(instance Misch Int (misch [a x] (+ a x)))
(instance Misch Float (misch [a x] (+ a (* 10.0 x))))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] misch)))
```

Ein `let` darf ihr einen weiteren Namen geben, im Körper und davor. Es zählt die Funktion, die er meint:

```fuga clean value=3,3,3,30,30
(let [t (+ (prev t 0) 1)
      f (fn [a x] (+ a x))]
  (every-when (= t 1) (let [g f] (fold 0 [1 2] g))))
;; === swap 3
(let [t (+ (prev t 0) 1)
      f (fn [a x] (+ a (* 10 x)))]
  (every-when (= t 1) (let [g f] (fold 0 [1 2] g))))
```

```fuga clean value=3,3,3,21,21
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(let [t (+ (prev t 0) 1)
      g summe]
  (every-when (= t 1) (g 1 2)))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(let [t (+ (prev t 0) 1)
      g summe]
  (every-when (= t 1) (g 1 2)))
```

```fuga clean value=3,3,3,30,30
(definterface Misch [t] (misch [(a t) (x t)] -> t))
(instance Misch Int (misch [a x] (+ a x)))
(let [t (+ (prev t 0) 1)
      g misch]
  (every-when (= t 1) (fold 0 [1 2] g)))
;; === swap 3
(definterface Misch [t] (misch [(a t) (x t)] -> t))
(instance Misch Int (misch [a x] (+ a (* 10 x))))
(let [t (+ (prev t 0) 1)
      g misch]
  (every-when (= t 1) (fold 0 [1 2] g)))
```

Was der Körper aufruft, darf selbst einen Namen weitergeben, und in einer Kette steht er dort, wo sie ihn ausschreibt ([[DEFOP-31]]):

```fuga clean value=4,4,4,31,31
(let [t      (+ (prev t 0) 1)
      f      (fn [a x] (+ a x))
      zusatz (fn [xs] (|> 0 (fold xs f) (+ 1)))]
  (every-when (= t 1) (zusatz [1 2])))
;; === swap 3
(let [t      (+ (prev t 0) 1)
      f      (fn [a x] (+ a (* 10 x)))
      zusatz (fn [xs] (|> 0 (fold xs f) (+ 1)))]
  (every-when (= t 1) (zusatz [1 2])))
```

Bekommt sie ein Operator, der sie nicht aufruft, zählt sie nicht, auch nicht über einen zweiten; so ist es für den Namen einer Methode schon entschieden ([[EVERY-20]]). `erst` gibt sie nur zurück, und aufgerufen wird sie dann von dem `fold`, der sie von ihm bekommt:

```fuga clean value=3,3,3,3,3
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop nie [(f (Fn [Int Int] Int)) (n Int)] -> Int n)
(defop weiter [(f (Fn [Int Int] Int))] -> Int (nie f 3))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (weiter summe)))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop nie [(f (Fn [Int Int] Int)) (n Int)] -> Int n)
(defop weiter [(f (Fn [Int Int] Int))] -> Int (nie f 3))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (weiter summe)))
```

```fuga clean value=4,4,4,4,4
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop nie [(f (Fn [Int Int] Int))] -> Int 3)
(let [t (+ (prev t 0) 1)
      z nie]
  (every-when (= t 1) (+ t (z summe))))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop nie [(f (Fn [Int Int] Int))] -> Int 3)
(let [t (+ (prev t 0) 1)
      z nie]
  (every-when (= t 1) (+ t (z summe))))
```

```fuga clean value=3,3,3,30,30
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop erst [(f (Fn [Int Int] Int)) (g (Fn [Int Int] Int))] -> (Fn [Int Int] Int) f)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] (erst summe (fn [a x] a)))))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop erst [(f (Fn [Int Int] Int)) (g (Fn [Int Int] Int))] -> (Fn [Int Int] Int) f)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] (erst summe (fn [a x] a)))))
```

```fuga clean value=3,3,3,3,3
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop erst [(f (Fn [Int Int] Int)) (g (Fn [Int Int] Int))] -> (Fn [Int Int] Int) f)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] (erst (fn [a x] (+ a x)) summe))))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop erst [(f (Fn [Int Int] Int)) (g (Fn [Int Int] Int))] -> (Fn [Int Int] Int) f)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (fold 0 [1 2] (erst (fn [a x] (+ a x)) summe))))
```

Ist der Operator, der sie bekommt, selbst ein Parameter, sagt der Aufruf, was er tut. `(fn [h] 3)` ruft nichts auf, und der Körper läuft nicht noch einmal; `(fn [h] (h 1))` ruft auf, was es bekommt:

```fuga clean value=4,4,4,4,4
(defop reicht [(g (Fn [(Fn [Int] Int)] Int)) (f (Fn [Int] Int))] -> Int (g f))
(let [t (+ (prev t 0) 1)
      f (fn [x] (* 1 x))]
  (every-when (= t 1) (+ t (reicht (fn [h] 3) f))))
;; === swap 3
(defop reicht [(g (Fn [(Fn [Int] Int)] Int)) (f (Fn [Int] Int))] -> Int (g f))
(let [t (+ (prev t 0) 1)
      f (fn [x] (* 10 x))]
  (every-when (= t 1) (+ t (reicht (fn [h] 3) f))))
```

```fuga clean value=2,2,2,14,14
(defop reicht [(g (Fn [(Fn [Int] Int)] Int)) (f (Fn [Int] Int))] -> Int (g f))
(let [t (+ (prev t 0) 1)
      f (fn [x] (* 1 x))]
  (every-when (= t 1) (+ t (reicht (fn [h] (h 1)) f))))
;; === swap 3
(defop reicht [(g (Fn [(Fn [Int] Int)] Int)) (f (Fn [Int] Int))] -> Int (g f))
(let [t (+ (prev t 0) 1)
      f (fn [x] (* 10 x))]
  (every-when (= t 1) (+ t (reicht (fn [h] (h 1)) f))))
```

Und von einer Methode in einem Operator mit Typvariable zählt nur die Instanz, die dieser Aufruf nimmt ([[IFACE-11]]). Die für `Int` ruft ihre Funktion nicht auf, die für `Float` schon:

```fuga clean value=5,5,5,5,5
(definterface Mische [t] (mische [(a t) (f (Fn [t] t))] -> t))
(instance Mische Int (mische [a f] a))
(instance Mische Float (mische [a f] (f a)))
(defop gib [(a t) (f (Fn [t] t))] -> t :where [(Mische t)] (mische a f))
(let [t (+ (prev t 0) 1) doppelt (fn [x] (* 2 x))]
  (every-when (= t 1) (+ t (gib 4 doppelt))))
;; === swap 3
(definterface Mische [t] (mische [(a t) (f (Fn [t] t))] -> t))
(instance Mische Int (mische [a f] a))
(instance Mische Float (mische [a f] (f a)))
(defop gib [(a t) (f (Fn [t] t))] -> t :where [(Mische t)] (mische a f))
(let [t (+ (prev t 0) 1) doppelt (fn [x] (* 3 x))]
  (every-when (= t 1) (+ t (gib 4 doppelt))))
```

Auch was eine Funktion aufruft, die im Körper steht, zählt nur, wo jemand sie aufruft. `nie` ruft sie nicht auf, und die neue `doppelt` ändert nichts:

```fuga clean value=5,5,5,5,5
(defop nie [(f (Fn [Int] Int)) (n Int)] -> Int n)
(let [t (+ (prev t 0) 1)
      doppelt (fn [x] (* 2 x))]
  (every-when (= t 1) (+ t (nie (fn [x] (doppelt x)) 4))))
;; === swap 3
(defop nie [(f (Fn [Int] Int)) (n Int)] -> Int n)
(let [t (+ (prev t 0) 1)
      doppelt (fn [x] (* 3 x))]
  (every-when (= t 1) (+ t (nie (fn [x] (doppelt x)) 4))))
```

Der Körper kann sie auch von dem Operator haben, in dem er steht. Zu jedem Aufruf gehört ein eigener Lauf, und es zählt, was dieser Aufruf ihm gibt. Der Swap ändert `summe`, und nur der erste läuft noch einmal:

```fuga clean value=[4|7],[4|7],[4|7],[34|7],[34|7]
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop halte [(t Int) (f (Fn [Int Int] Int))] -> Int
  (every-when (= t 1) (fold t [1 2] f)))
(let [t (+ (prev t 0) 1)]
  [(halte t summe) (halte t (fn [a x] (+ a (* 2 x))))])
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop halte [(t Int) (f (Fn [Int Int] Int))] -> Int
  (every-when (= t 1) (fold t [1 2] f)))
(let [t (+ (prev t 0) 1)]
  [(halte t summe) (halte t (fn [a x] (+ a (* 2 x))))])
```

Das gilt auch, wenn dieser Operator sie selbst nur bekommen hat:

```fuga clean value=3,3,3,30,30
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop halte [(t Int) (f (Fn [Int Int] Int))] -> Int
  (every-when (= t 1) (fold 0 [1 2] f)))
(defop aussen [(t Int) (f (Fn [Int Int] Int))] -> Int (halte t f))
(let [t (+ (prev t 0) 1)]
  (aussen t summe))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop halte [(t Int) (f (Fn [Int Int] Int))] -> Int
  (every-when (= t 1) (fold 0 [1 2] f)))
(defop aussen [(t Int) (f (Fn [Int Int] Int))] -> Int (halte t f))
(let [t (+ (prev t 0) 1)]
  (aussen t summe))
```

Oder ein Aufruf gibt sie, und sie hat davor ihren Namen bekommen:

```fuga clean value=6,6,6,-6,-6
(defop misch [(k Int)] -> (Fn [Int Int] Int)
  (let [d (* 2 k)] (fn [a x] (+ a (* d x)))))
(let [t (+ (prev t 0) 1)
      f (misch 1)]
  (every-when (= t 1) (fold 0 [1 2] f)))
;; === swap 3
(defop misch [(k Int)] -> (Fn [Int Int] Int)
  (let [d (* 2 k)] (fn [a x] (- a (* d x)))))
(let [t (+ (prev t 0) 1)
      f (misch 1)]
  (every-when (= t 1) (fold 0 [1 2] f)))
```

Wer sie gibt, darf unter einem zweiten Namen gerufen sein. Es zählt, was dieser Aufruf gibt: Beide rufen `erst` als `z`, der Swap ändert nur `plus`, und nur der erste Körper läuft noch einmal:

```fuga clean value=[3|-2],[3|-2],[3|-2],[30|-2],[30|-2]
(defop erst [(f (Fn [Int Int] Int))] -> (Fn [Int Int] Int) (fn [a x] (f a x)))
(let [t     (+ (prev t 0) 1)
      z     erst
      plus  (z (fn [a x] (+ a x)))
      minus (z (fn [a x] (- a x)))]
  [(every-when (= t 1) (fold 0 [1 2] plus))
   (every-when (= t 1) (+ t (fold 0 [1 2] minus)))])
;; === swap 3
(defop erst [(f (Fn [Int Int] Int))] -> (Fn [Int Int] Int) (fn [a x] (f a x)))
(let [t     (+ (prev t 0) 1)
      z     erst
      plus  (z (fn [a x] (+ a (* 10 x))))
      minus (z (fn [a x] (- a x)))]
  [(every-when (= t 1) (fold 0 [1 2] plus))
   (every-when (= t 1) (+ t (fold 0 [1 2] minus)))])
```

```fuga clean value=1,1,1,40,40
(let [t     (+ (prev t 0) 1)
      macht (fn [k] (fn [x] (* k x)))
      z     macht
      f     (z 1)]
  (every-when (= t 1) (f t)))
;; === swap 3
(let [t     (+ (prev t 0) 1)
      macht (fn [k] (fn [x] (* 10 k x)))
      z     macht
      f     (z 1)]
  (every-when (= t 1) (f t)))
```

Bekommt ein `fn` die Funktion und gibt eine, die sie aufruft, zählt, was dieser Aufruf ihm gibt:

```fuga clean value=1,1,1,40,40
(let [t    (+ (prev t 0) 1)
      erst (fn [f] (fn [x] (f x)))
      h    (erst (fn [x] (* 1 x)))]
  (every-when (= t 1) (h t)))
;; === swap 3
(let [t    (+ (prev t 0) 1)
      erst (fn [f] (fn [x] (f x)))
      h    (erst (fn [x] (* 10 x)))]
  (every-when (= t 1) (h t)))
```

Von zwei Aufrufen von `erst` ändert der Swap hier nur, was der erste ihm gibt, und nur der erste Körper läuft noch einmal:

```fuga clean value=[1|2],[1|2],[1|2],[40|2],[40|2]
(let [t    (+ (prev t 0) 1)
      erst (fn [f] (fn [x] (f x)))
      h    (erst (fn [x] (* 1 x)))
      k    (erst (fn [x] (* 2 x)))]
  [(every-when (= t 1) (h t)) (every-when (= t 1) (k t))])
;; === swap 3
(let [t    (+ (prev t 0) 1)
      erst (fn [f] (fn [x] (f x)))
      h    (erst (fn [x] (* 10 x)))
      k    (erst (fn [x] (* 2 x)))]
  [(every-when (= t 1) (h t)) (every-when (= t 1) (k t))])
```

Das gilt auch zweimal über denselben Operator oder denselben `fn`, ob er die Funktion aufruft oder nur zurückgibt. Der äußere Aufruf bekommt sie vom inneren:

```fuga clean value=1,1,1,40,40
(defop erst [(f (Fn [Int] Int))] -> (Fn [Int] Int) (fn [x] (f x)))
(let [t (+ (prev t 0) 1)
      h (erst (erst (fn [x] (* 1 x))))]
  (every-when (= t 1) (h t)))
;; === swap 3
(defop erst [(f (Fn [Int] Int))] -> (Fn [Int] Int) (fn [x] (f x)))
(let [t (+ (prev t 0) 1)
      h (erst (erst (fn [x] (* 10 x))))]
  (every-when (= t 1) (h t)))
```

```fuga clean value=1,1,1,40,40
(defop erst [(f (Fn [Int] Int))] -> (Fn [Int] Int) (fn [x] (f x)))
(let [t (+ (prev t 0) 1)
      i (erst (fn [x] (* 1 x)))
      h (erst i)]
  (every-when (= t 1) (h t)))
;; === swap 3
(defop erst [(f (Fn [Int] Int))] -> (Fn [Int] Int) (fn [x] (f x)))
(let [t (+ (prev t 0) 1)
      i (erst (fn [x] (* 10 x)))
      h (erst i)]
  (every-when (= t 1) (h t)))
```

```fuga clean value=[1|2],[1|2],[1|2],[40|2],[40|2]
(let [t    (+ (prev t 0) 1)
      nimm (fn [g] g)
      h    (nimm (nimm (fn [x] (* 1 x))))
      k    (nimm (nimm (fn [x] (* 2 x))))]
  [(every-when (= t 1) (h t)) (every-when (= t 1) (k t))])
;; === swap 3
(let [t    (+ (prev t 0) 1)
      nimm (fn [g] g)
      h    (nimm (nimm (fn [x] (* 10 x))))
      k    (nimm (nimm (fn [x] (* 2 x))))]
  [(every-when (= t 1) (h t)) (every-when (= t 1) (k t))])
```

```fuga clean value=1,1,1,40,40
(let [t    (+ (prev t 0) 1)
      zwei (fn [s] (fn [z] (s (s z))))
      w    (zwei (zwei (fn [g] g)))
      h    (w (fn [x] (* 1 x)))]
  (every-when (= t 1) (h t)))
;; === swap 3
(let [t    (+ (prev t 0) 1)
      zwei (fn [s] (fn [z] (s (s z))))
      w    (zwei (zwei (fn [g] g)))
      h    (w (fn [x] (* 10 x)))]
  (every-when (= t 1) (h t)))
```

```fuga clean value=1,1,1,40,40
(let [t     (+ (prev t 0) 1)
      kette (fn [a b] (fn [z] (a (b z))))
      p     (kette (fn [f] f) (fn [f] f))
      v     (kette p p)
      h     (v (fn [x] (* 1 x)))]
  (every-when (= t 1) (h t)))
;; === swap 3
(let [t     (+ (prev t 0) 1)
      kette (fn [a b] (fn [z] (a (b z))))
      p     (kette (fn [f] f) (fn [f] f))
      v     (kette p p)
      h     (v (fn [x] (* 10 x)))]
  (every-when (= t 1) (h t)))
```

Ebenso, wenn der Name am Kopf des Aufrufs selbst für etwas steht, das ein Aufruf oder ein Parameter gibt:

```fuga clean value=2,2,2,41,41
(let [t     (+ (prev t 0) 1)
      nach  (fn [f] (fn [g] (fn [x] (f (g x)))))
      plus  (nach (fn [x] (+ x 1)))
      h     (plus (fn [x] (* 1 x)))]
  (every-when (= t 1) (h t)))
;; === swap 3
(let [t     (+ (prev t 0) 1)
      nach  (fn [f] (fn [g] (fn [x] (f (g x)))))
      plus  (nach (fn [x] (+ x 1)))
      h     (plus (fn [x] (* 10 x)))]
  (every-when (= t 1) (h t)))
```

```fuga clean value=1,1,1,40,40
(defop erst [(f (Fn [Int] Int))] -> (Fn [Int] Int) (fn [x] (f x)))
(defop wende [(m (Fn [(Fn [Int] Int)] (Fn [Int] Int))) (f (Fn [Int] Int))] -> (Fn [Int] Int) (m f))
(let [t (+ (prev t 0) 1)
      h (wende erst (fn [x] (* 1 x)))]
  (every-when (= t 1) (h t)))
;; === swap 3
(defop erst [(f (Fn [Int] Int))] -> (Fn [Int] Int) (fn [x] (f x)))
(defop wende [(m (Fn [(Fn [Int] Int)] (Fn [Int] Int))) (f (Fn [Int] Int))] -> (Fn [Int] Int) (m f))
(let [t (+ (prev t 0) 1)
      h (wende erst (fn [x] (* 10 x)))]
  (every-when (= t 1) (h t)))
```

Was um den `fn` herum einen Namen hat, meint dort, was es neben ihm meint: `k` ruft auf, was dieser Aufruf von `lauf` gibt. Einen neuen Namen, den ein Zuordnungshinweis nennt, zählt der Swap auch hier nicht als Änderung ([[SWAP-46]]):

```fuga clean value=1,1,1,40,40
(defop lauf [(m (Fn [Int] Int)) (t Int)] -> Int
  (let [k    (fn [x] (m x))
        erst (fn [f] (fn [x] (f (k x))))
        h    (erst (fn [x] x))]
    (every-when (= t 1) (h t))))
(let [t (+ (prev t 0) 1)]
  (lauf (fn [x] (* 1 x)) t))
;; === swap 3
(defop lauf [(m (Fn [Int] Int)) (t Int)] -> Int
  (let [k    (fn [x] (m x))
        erst (fn [f] (fn [x] (f (k x))))
        h    (erst (fn [x] x))]
    (every-when (= t 1) (h t))))
(let [t (+ (prev t 0) 1)]
  (lauf (fn [x] (* 10 x)) t))
```

```fuga clean value=3,3,3,103,103
(let [t    (+ (prev t 0) 1)
      k    3
      erst (fn [f] (fn [x] (f (* k x))))
      h    (erst (fn [x] x))]
  (every-when (= t 1) (h t)))
;; === swap 3
(Moved [main k] [main mal])
(let [t    (+ (prev t 0) 1)
      mal  3
      erst (fn [f] (fn [x] (f (* mal x))))
      h    (erst (fn [x] x))]
  (+ 100 (every-when (= t 1) (h t))))
```

Welche Instanz eine Methode in einer solchen Funktion nimmt, sagt der Operator, in dem sie steht, und nicht der, der sie aufruft. `mach` steht hier mit einem `Int`, `ruft` mit einem `Float`:

```fuga clean value=1,1,1,40,40
(definterface Hoch [t] (hoch [(x t)] -> Int))
(instance Hoch Int (hoch [x] (* 1 x)))
(instance Hoch Float (hoch [x] 0))
(defop ruft [(k t) (f (Fn [Int] (Fn [Int] Int)))] -> (Fn [Int] Int) (f 1))
(defop mach [(k t)] -> (Fn [Int] Int) :where [(Hoch t)] (ruft 1.0 (fn [q] (fn [x] (* x (hoch k))))))
(let [t (+ (prev t 0) 1)
      h (mach 1)]
  (every-when (= t 1) (h t)))
;; === swap 3
(definterface Hoch [t] (hoch [(x t)] -> Int))
(instance Hoch Int (hoch [x] (* 10 x)))
(instance Hoch Float (hoch [x] 0))
(defop ruft [(k t) (f (Fn [Int] (Fn [Int] Int)))] -> (Fn [Int] Int) (f 1))
(defop mach [(k t)] -> (Fn [Int] Int) :where [(Hoch t)] (ruft 1.0 (fn [q] (fn [x] (* x (hoch k))))))
(let [t (+ (prev t 0) 1)
      h (mach 1)]
  (every-when (= t 1) (h t)))
```

Kommt der Körper zweimal durch denselben Operator und nimmt eine Methode darin beim zweiten Mal eine andere Instanz ([[IFACE-11]]), zählt auch die:

```fuga clean value=1,1,1,40,40
(definterface Macht [t] (macht [(k t)] -> (Fn [Int] Int)))
(instance Macht Int (macht [k] (fn [x] (* 1 x))))
(instance Macht Float (macht [k] (geb 1)))
(defop geb [(k s)] -> (Fn [Int] Int) :where [(Macht s)] (macht k))
(let [t (+ (prev t 0) 1)
      h (geb 1.0)]
  (every-when (= t 1) (h t)))
;; === swap 3
(definterface Macht [t] (macht [(k t)] -> (Fn [Int] Int)))
(instance Macht Int (macht [k] (fn [x] (* 10 x))))
(instance Macht Float (macht [k] (geb 1)))
(defop geb [(k s)] -> (Fn [Int] Int) :where [(Macht s)] (macht k))
(let [t (+ (prev t 0) 1)
      h (geb 1.0)]
  (every-when (= t 1) (h t)))
```

Ruft ein Operator sich selbst auf, kann jede Runde einem Parameter geben, was in der vorigen ein anderer hatte. Hier kommt die letzte Funktion erst in der fünften Runde an den ersten Platz:

```fuga clean value=1,1,1,40,40
(defop dreh [(n Int) (a (Fn [Int] Int)) (b (Fn [Int] Int)) (c (Fn [Int] Int)) (d (Fn [Int] Int)) (e (Fn [Int] Int)) (x Int)] -> Int
  (if (< n 1) (a x) (dreh (- n 1) b c d e a x)))
(let [t (+ (prev t 0) 1)
      f (fn [x] x)]
  (every-when (= t 1) (dreh 4 f f f f (fn [x] (* 1 x)) t)))
;; === swap 3
(defop dreh [(n Int) (a (Fn [Int] Int)) (b (Fn [Int] Int)) (c (Fn [Int] Int)) (d (Fn [Int] Int)) (e (Fn [Int] Int)) (x Int)] -> Int
  (if (< n 1) (a x) (dreh (- n 1) b c d e a x)))
(let [t (+ (prev t 0) 1)
      f (fn [x] x)]
  (every-when (= t 1) (dreh 4 f f f f (fn [x] (* 10 x)) t)))
```

Auf keinem Weg durch die drei Aufrufe kommt hier `u` an einen Parameter, und der Körper läuft nicht noch einmal:

```fuga clean value=4,4,4,4,4
(defop w [(n Int) (a (Fn [Int] Int)) (b (Fn [Int] Int))] -> Int
  (if (< n 1) (a 1) (+ (+ (w (- n 1) b a) (w (- n 1) a b)) (w (- n 1) a a))))
(let [t (+ (prev t 0) 1)
      i (fn [x] x) 
      u (fn [x] (* 1 x))]
  (every-when (= t 1) (+ t (w 1 i i))))
;; === swap 3
(defop w [(n Int) (a (Fn [Int] Int)) (b (Fn [Int] Int))] -> Int
  (if (< n 1) (a 1) (+ (+ (w (- n 1) b a) (w (- n 1) a b)) (w (- n 1) a a))))
(let [t (+ (prev t 0) 1)
      i (fn [x] x) 
      u (fn [x] (* 10 x))]
  (every-when (= t 1) (+ t (w 1 i i))))
```

Gibt er dabei nie eine Funktion, ruft der Körper keine auf, die sich ändert:

```fuga clean value=1,1,1,1,1
(defop ewig [(f (Fn [Int] Int))] -> (Fn [Int] Int) (ewig (fn [x] (f x))))
(let [t (+ (prev t 0) 1)
      h (ewig (fn [x] (* 1 x)))]
  (every-when (= t 1) (+ t (try (h 1) :else 0))))
;; === swap 3
(defop ewig [(f (Fn [Int] Int))] -> (Fn [Int] Int) (ewig (fn [x] (f x))))
(let [t (+ (prev t 0) 1)
      h (ewig (fn [x] (* 10 x)))]
  (every-when (= t 1) (+ t (try (h 1) :else 0))))
```

Auch eine Methode kann sie geben, selbst oder als das, was sie bekommt:

```fuga clean value=1,1,1,40,40
(definterface Macht [t] (macht [(k t)] -> (Fn [Int] Int)))
(instance Macht Int (macht [k] (fn [x] (* 1 x))))
(let [t (+ (prev t 0) 1)
      f (macht 1)]
  (every-when (= t 1) (f t)))
;; === swap 3
(definterface Macht [t] (macht [(k t)] -> (Fn [Int] Int)))
(instance Macht Int (macht [k] (fn [x] (* 10 x))))
(let [t (+ (prev t 0) 1)
      f (macht 1)]
  (every-when (= t 1) (f t)))
```

```fuga clean value=[1|2],[1|2],[1|2],[40|2],[40|2]
(definterface Reicht [t] (reicht [(k t) (g (Fn [Int] Int))] -> (Fn [Int] Int)))
(instance Reicht Int (reicht [k g] (fn [x] (g x))))
(let [t (+ (prev t 0) 1)
      z reicht
      f (z 1 (fn [x] (* 1 x)))
      h (z 1 (fn [x] (* 2 x)))]
  [(every-when (= t 1) (f t)) (every-when (= t 1) (h t))])
;; === swap 3
(definterface Reicht [t] (reicht [(k t) (g (Fn [Int] Int))] -> (Fn [Int] Int)))
(instance Reicht Int (reicht [k g] (fn [x] (g x))))
(let [t (+ (prev t 0) 1)
      z reicht
      f (z 1 (fn [x] (* 10 x)))
      h (z 1 (fn [x] (* 2 x)))]
  [(every-when (= t 1) (f t)) (every-when (= t 1) (h t))])
```

Von zwei Funktionen, die ein `fn` oder ein Operator bekommt, zählt nur die, die er gibt:

```fuga clean value=[1|2],[1|2],[1|2],[40|2],[40|2]
(let [t     (+ (prev t 0) 1)
      nimmt (fn [g] g)
      f     (nimmt (fn [x] (* 1 x)))
      h     (nimmt (fn [x] (* 2 x)))]
  [(every-when (= t 1) (f t)) (every-when (= t 1) (h t))])
;; === swap 3
(let [t     (+ (prev t 0) 1)
      nimmt (fn [g] g)
      f     (nimmt (fn [x] (* 10 x)))
      h     (nimmt (fn [x] (* 2 x)))]
  [(every-when (= t 1) (f t)) (every-when (= t 1) (h t))])
```

```fuga clean value=2,2,2,2,2
(defop zweite [(g (Fn [Int] Int)) (h (Fn [Int] Int))] -> (Fn [Int] Int)
  (let [y (g 1)] h))
(let [t (+ (prev t 0) 1)
      f (zweite (fn [x] (* 1 x)) (fn [x] (* 2 x)))]
  (every-when (= t 1) (f t)))
;; === swap 3
(defop zweite [(g (Fn [Int] Int)) (h (Fn [Int] Int))] -> (Fn [Int] Int)
  (let [y (g 1)] h))
(let [t (+ (prev t 0) 1)
      f (zweite (fn [x] (* 10 x)) (fn [x] (* 2 x)))]
  (every-when (= t 1) (f t)))
```

Ruft die Funktion eine, die der Operator um den Körper bekommt, zählt auch die:

```fuga clean value=1,1,1,40,40
(defop reicht [(g (Fn [Int] Int))] -> (Fn [Int] Int) (fn [x] (g x)))
(defop lauf [(k (Fn [Int] Int)) (t Int)] -> Int
  (let [f (reicht (fn [x] (k x)))]
    (every-when (= t 1) (f t))))
(let [t (+ (prev t 0) 1)]
  (lauf (fn [x] (* 1 x)) t))
;; === swap 3
(defop reicht [(g (Fn [Int] Int))] -> (Fn [Int] Int) (fn [x] (g x)))
(defop lauf [(k (Fn [Int] Int)) (t Int)] -> Int
  (let [f (reicht (fn [x] (k x)))]
    (every-when (= t 1) (f t))))
(let [t (+ (prev t 0) 1)]
  (lauf (fn [x] (* 10 x)) t))
```

Ruft ein Operator mit Typvariable darin eine Methode, sagt der Aufruf unter dem zweiten Namen, welche Instanz gilt:

```fuga clean value=1,1,1,40,40
(definterface Mal [t] (mal [(k t)] -> Int))
(instance Mal Int (mal [k] (* 1 k)))
(defop macht [(k s)] -> (Fn [s] Int) :where [(Mal s)] (fn [x] (mal x)))
(let [t (+ (prev t 0) 1)
      z macht
      f (z 1)]
  (every-when (= t 1) (f t)))
;; === swap 3
(definterface Mal [t] (mal [(k t)] -> Int))
(instance Mal Int (mal [k] (* 10 k)))
(defop macht [(k s)] -> (Fn [s] Int) :where [(Mal s)] (fn [x] (mal x)))
(let [t (+ (prev t 0) 1)
      z macht
      f (z 1)]
  (every-when (= t 1) (f t)))
```

Was nur ein `:default` nennt, zählt dort, wo es gilt. Der erste Aufruf gibt eine eigene Funktion, der zweite nicht:

```fuga clean value=[2|4],[2|4],[2|4],[2|25],[2|25]
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop paar [:f (f (Fn [Int Int] Int) :default summe)] -> Int (f 1 2))
(let [t (+ (prev t 0) 1)]
  [(every-when (= t 1) (+ t (paar :f (fn [a x] a))))
   (every-when (= t 1) (+ t (paar)))])
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop paar [:f (f (Fn [Int Int] Int) :default summe)] -> Int (f 1 2))
(let [t (+ (prev t 0) 1)]
  [(every-when (= t 1) (+ t (paar :f (fn [a x] a))))
   (every-when (= t 1) (+ t (paar)))])
```

```fuga clean value=4,4,4,25,25
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop paar [:f (f (Fn [Int Int] Int) :default summe)] -> Int (f 1 2))
(let [t (+ (prev t 0) 1)
      z paar]
  (every-when (= t 1) (+ t (z))))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop paar [:f (f (Fn [Int Int] Int) :default summe)] -> Int (f 1 2))
(let [t (+ (prev t 0) 1)
      z paar]
  (every-when (= t 1) (+ t (z))))
```

Ein Operator darf sie auch an sich selbst weitergeben:

```fuga clean value=3,3,3,21,21
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop spaeter [(f (Fn [Int Int] Int)) (n Int)] -> Int (if (< n 1) (f 1 2) (spaeter f (- n 1))))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (spaeter summe 2)))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop spaeter [(f (Fn [Int Int] Int)) (n Int)] -> Int (if (< n 1) (f 1 2) (spaeter f (- n 1))))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (spaeter summe 2)))
```

Kommt in jeder Runde derselbe Code und bleibt er gleich, bleibt auch das Ergebnis stehen:

```fuga clean value=4,4,14,14
(defop f [(n Int)] -> Int
  (let [g (fn [x] (if (< x 1) 0 (+ 1 (f (- x 1)))))] (g n)))
(let [t (+ (prev t 0) 1)] (+ 0 (every-when (= t 1) (+ t (f 3)))))
;; === swap 2
(defop f [(n Int)] -> Int
  (let [g (fn [x] (if (< x 1) 0 (+ 1 (f (- x 1)))))] (g n)))
(let [t (+ (prev t 0) 1)] (+ 10 (every-when (= t 1) (+ t (f 3)))))
```

Auch ein `fn` kann sie geben. Es zählt nur der Aufruf, der sie gibt: Der Swap ändert `laut`, und nur der zweite Körper läuft noch einmal:

```fuga clean value=[4|4],[4|4],[4|4],[4|1],[4|1]
(let [t     (+ (prev t 0) 1)
      misch (fn [k] (fn [a x] (+ a (* k x))))
      laut  (fn [k] (fn [a x] (+ a (* k x))))
      f     (misch 1)
      g     (laut 1)]
  [(every-when (= t 1) (fold t [1 2] f))
   (every-when (= t 1) (fold t [1 2] g))])
;; === swap 3
(let [t     (+ (prev t 0) 1)
      misch (fn [k] (fn [a x] (+ a (* k x))))
      laut  (fn [k] (fn [a x] (- a (* k x))))
      f     (misch 1)
      g     (laut 1)]
  [(every-when (= t 1) (fold t [1 2] f))
   (every-when (= t 1) (fold t [1 2] g))])
```

Gibt der `fn` zurück, was er bekommt, zählt, was dieser Aufruf ihm gibt:

```fuga clean value=[4|7],[4|7],[4|7],[4|-2],[4|-2]
(let [t    (+ (prev t 0) 1)
      nimm (fn [h] h)
      f    (nimm (fn [a x] (+ a x)))
      g    (nimm (fn [a x] (+ a (* 2 x))))]
  [(every-when (= t 1) (fold t [1 2] f))
   (every-when (= t 1) (fold t [1 2] g))])
;; === swap 3
(let [t    (+ (prev t 0) 1)
      nimm (fn [h] h)
      f    (nimm (fn [a x] (+ a x)))
      g    (nimm (fn [a x] (- a (* 2 x))))]
  [(every-when (= t 1) (fold t [1 2] f))
   (every-when (= t 1) (fold t [1 2] g))])
```

Auch ein `fn` kann sie aufrufen:

```fuga clean value=3,3,3,21,21
(let [t     (+ (prev t 0) 1)
      summe (fn [a x] (+ a x))
      paar  (fn [f] (f 1 2))]
  (every-when (= t 1) (paar summe)))
;; === swap 3
(let [t     (+ (prev t 0) 1)
      summe (fn [a x] (+ a (* 10 x)))
      paar  (fn [f] (f 1 2))]
  (every-when (= t 1) (paar summe)))
```

Bekommt ein Operator zwei und ruft nur eine auf, zählt nur die. Hier ändert der Swap die andere:

```fuga clean value=5,5,5,5,5
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop nie [(f (Fn [Int Int] Int)) (n Int)] -> Int n)
(defop beide [(f (Fn [Int Int] Int)) (g (Fn [Int Int] Int))] -> Int (+ (f 1 2) (nie g 3)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (beide (fn [a x] a) summe))))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop nie [(f (Fn [Int Int] Int)) (n Int)] -> Int n)
(defop beide [(f (Fn [Int Int] Int)) (g (Fn [Int Int] Int))] -> Int (+ (f 1 2) (nie g 3)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (beide (fn [a x] a) summe))))
```

Ruft der Operator seinen `:default` nicht auf, zählt auch der nicht:

```fuga clean value=3,3,3,3,3
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop nie [(n Int) :f (f (Fn [Int Int] Int) :default summe)] -> Int n)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (nie 2))))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop nie [(n Int) :f (f (Fn [Int Int] Int) :default summe)] -> Int n)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (nie 2))))
```

Gibt ein Aufruf sie und ruft sie dann niemand auf, zählt sie nicht:

```fuga clean value=3,3,3,3,3
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(defop gib [] -> (Fn [Int Int] Int) summe)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (let [g (gib)] (+ t 2))))
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(defop gib [] -> (Fn [Int Int] Int) summe)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (let [g (gib)] (+ t 2))))
```

Nennt der Körper sie nur in einer Bindung, ruft er sie nicht auf ([[EVERY-20]]), auch wenn ein anderer Ausdruck es tut:

```fuga clean value=[3|3],[3|3],[3|3],[3|21],[3|21]
(defop summe [(a Int) (x Int)] -> Int (+ a x))
(let [t (+ (prev t 0) 1)
      h (every-when (= t 1) (let [g summe] (+ 1 2)))]
  [h (summe 1 2)])
;; === swap 3
(defop summe [(a Int) (x Int)] -> Int (+ a (* 10 x)))
(let [t (+ (prev t 0) 1)
      h (every-when (= t 1) (let [g summe] (+ 1 2)))]
  [h (summe 1 2)])
```

In einem `Some` lässt das Modell eine Funktion stehen (Kasten `function-inside` in [[50-fn]]). Nimmt ein Muster sie heraus und ruft der Körper sie dann auf, zählt sie ebenso:

```fuga clean value=2,2,2,12,12
(let [t (+ (prev t 0) 1)
      f (fn [x] (* 2 x))
      o (Some f)]
  (every-when (= t 1) (match o ((Some g) (g t)) ((None) 0))))
;; === swap 3
(let [t (+ (prev t 0) 1)
      f (fn [x] (* 3 x))
      o (Some f)]
  (every-when (= t 1) (match o ((Some g) (g t)) ((None) 0))))
```

Auch über einen Aufruf, der das `Some` gibt, ein `if`, das es weitergibt, und einen Parameter, der es bekommt; hier läuft `zweimal` durch zwei `Some`:

```fuga clean value=4,4,4,24,24
(defop doppelt [] -> (Option (Fn [Int] Int)) (Some (fn [x] (* 2 x))))
(defop zweimal [(o (Option (Option (Fn [Int] Int)))) (n Int)] -> Int
  (match o ((Some (Some g)) (+ (g n) (g n))) (_ 0)))
(let [t (+ (prev t 0) 1)
      o (if (< t 9) (doppelt) (None))]
  (every-when (= t 1) (zweimal (Some o) t)))
;; === swap 3
(defop doppelt [] -> (Option (Fn [Int] Int)) (Some (fn [x] (* 3 x))))
(defop zweimal [(o (Option (Option (Fn [Int] Int)))) (n Int)] -> Int
  (match o ((Some (Some g)) (+ (g n) (g n))) (_ 0)))
(let [t (+ (prev t 0) 1)
      o (if (< t 9) (doppelt) (None))]
  (every-when (= t 1) (zweimal (Some o) t)))
```

Hält der Körper sie nur, ruft er sie nicht auf, und das neue `doppelt` ändert nichts:

```fuga clean value=1,1,1,1,1
(defop doppelt [(x Int)] -> Int (* 2 x))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (let [o (Some doppelt)] t)))
;; === swap 3
(defop doppelt [(x Int)] -> Int (* 3 x))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (let [o (Some doppelt)] t)))
```

Ebenso, wenn sie nur in einem `Some` steht, auf das ein `match` blickt, und ein anderes die Funktion gibt, die er aufruft:

```fuga clean value=1,1,1,1,1
(defop doppelt [(x Int)] -> Int (* 2 x))
(defop gleich [(x Int)] -> Int x)
(let [t (+ (prev t 0) 1)
      o (Some doppelt)
      p (match o ((Some h) (Some gleich)) ((None) (None)))]
  (every-when (= t 1) (match p ((Some g) (g t)) ((None) 0))))
;; === swap 3
(defop doppelt [(x Int)] -> Int (* 3 x))
(defop gleich [(x Int)] -> Int x)
(let [t (+ (prev t 0) 1)
      o (Some doppelt)
      p (match o ((Some h) (Some gleich)) ((None) (None)))]
  (every-when (= t 1) (match p ((Some g) (g t)) ((None) 0))))
```

Auch wenn er sie aus dem `Some` nimmt, aber nicht aufruft, oder wenn sie in einem `Ok` oder `Err` steht:

```fuga clean value=1,1,1,1,1
(defop doppelt [(x Int)] -> Int (* 2 x))
(let [t (+ (prev t 0) 1)
      o (Some doppelt)]
  (every-when (= t 1) (match o ((Some g) t) ((None) 0))))
;; === swap 3
(defop doppelt [(x Int)] -> Int (* 3 x))
(let [t (+ (prev t 0) 1)
      o (Some doppelt)]
  (every-when (= t 1) (match o ((Some g) t) ((None) 0))))
```

```fuga clean value=1,1,1,1,1
(defop doppelt [(x Int)] -> Int (* 2 x))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (let [o (Ok doppelt)] t)))
;; === swap 3
(defop doppelt [(x Int)] -> Int (* 3 x))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (let [o (Ok doppelt)] t)))
```

```fuga clean value=1,1,1,1,1
(defop doppelt [(x Int)] -> Int (* 2 x))
(defop statt [] -> (Result Int (Fn [Int] Int)) (Err doppelt))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (let [o (statt)] t)))
;; === swap 3
(defop doppelt [(x Int)] -> Int (* 3 x))
(defop statt [] -> (Result Int (Fn [Int] Int)) (Err doppelt))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (let [o (statt)] t)))
```

Ruft er sie auf, nachdem ein `let` in dem steht, worauf das `match` blickt, zählt sie:

```fuga clean value=2,2,2,12,12
(let [t (+ (prev t 0) 1)
      f (fn [x] (* 2 x))]
  (every-when (= t 1) (match (let [g f] (Some g)) ((Some h) (h t)) ((None) 0))))
;; === swap 3
(let [t (+ (prev t 0) 1)
      f (fn [x] (* 3 x))]
  (every-when (= t 1) (match (let [g f] (Some g)) ((Some h) (h t)) ((None) 0))))
```

Eine Methode, die er einem Operator gibt, der sie nicht weitergibt, ruft er auch nicht auf:

```fuga clean value=4,4,4,4,4
(definterface Misch [t] (misch [(a t) (x t)] -> t))
(instance Misch Int (misch [a x] (+ a x)))
(defop erst [(f (Fn [Int Int] Int)) (g (Fn [Int Int] Int))] -> (Fn [Int Int] Int) f)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (fold 0 [1 2] (erst (fn [a x] (+ a x)) misch)))))
;; === swap 3
(definterface Misch [t] (misch [(a t) (x t)] -> t))
(instance Misch Int (misch [a x] (+ a (* 10 x))))
(defop erst [(f (Fn [Int Int] Int)) (g (Fn [Int Int] Int))] -> (Fn [Int Int] Int) f)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (fold 0 [1 2] (erst (fn [a x] (+ a x)) misch)))))
```
