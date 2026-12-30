---
type: rule
id: SWAP-37
title: "Was darin steht, geht mit"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`named_pair` ([[69-swap]]) macht aus den beiden Ausdrücken ein Paar, in dem alle Schritte der Zuordnung gelten"
---
# SWAP-37 Was darin steht, geht mit

> Was im Ausdruck einer genannten Stelle steht, geht mit ihr, und der Swap ordnet es darin zu wie in einem zugeordneten Körper.

Satz 3 ([[ADR-0144]]). Ein zweiter Draht aus einem Aufruf ohne Namen: Der Editor gibt ihm einen Namen, `weich1`, und der Zustand in `weich` geht mit:

```fuga finding=W-HINWEIS-39@2,W-HINWEIS-39@8 value=8.0,12.0,14.0,17.5,18.25,18.625
(defop weich [(ziel Float)] -> Float
  (let [s (+ (* 0.5 (prev s 0.0)) (* 0.5 ziel))] s))
(let [licht (* 2.0 (weich 8.0))]
  licht)
;; === swap 3
(Moved [main licht weich] [main weich1])
(defop weich [(ziel Float)] -> Float
  (let [s (+ (* 0.5 (prev s 0.0)) (* 0.5 ziel))] s))
(let [weich1 (weich 8.0)
      licht (* 2.0 weich1)
      rand (- weich1 5.0)]
  (+ licht rand))
```

Ebenso die Hüllkurve aus SZ-02, deren Zelle in `huelle` niemand nennt:

```fuga clean value=0.0,0.0,0.125,0.25,0.375,1.5,1.5,1.5,1.3125
(defop huelle [(gate Bool) (an Float) (ab Float)] -> Float
  (let [lvl (if gate
              (let [x (+ (prev lvl 0.0) an)] (if (< 1.0 x) 1.0 x))
              (let [x (- (prev lvl 0.0) ab)] (if (< x 0.0) 0.0 x)))]
    lvl))
(let [t    (+ (prev t 0) 1)
      gate (if (< t 3) false (< t 9))
      ton  (* 0.5 (huelle gate 0.25 0.125))]
  ton)
;; === swap 5
(Moved [main ton huelle] [main huelle1])
(defop huelle [(gate Bool) (an Float) (ab Float)] -> Float
  (let [lvl (if gate
              (let [x (+ (prev lvl 0.0) an)] (if (< 1.0 x) 1.0 x))
              (let [x (- (prev lvl 0.0) ab)] (if (< x 0.0) 0.0 x)))]
    lvl))
(let [t       (+ (prev t 0) 1)
      gate    (if (< t 3) false (< t 9))
      huelle1 (huelle gate 0.25 0.125)
      ton     (* 0.5 huelle1)
      hell    huelle1]
  (+ ton hell))
```

Gruppieren: `licht` wandert in einen Operator, und seine Zelle mit ihm. Ebenso zurück, wenn der Editor die Definition auflöst:

```fuga clean value=1,3,33,73,78,84
(let [t (+ (prev t 0) 1)
      summe (+ (prev summe 0) t)]
  summe)
;; === swap 2
(Moved [main summe] [main gruppe summe])
(defop gruppe [(t Int)] -> Int
  (let [summe (+ (prev summe 0) (* 10 t))] summe))
(let [t (+ (prev t 0) 1)]
  (gruppe t))
;; === swap 4
(Moved [main gruppe summe] [main summe])
(let [t (+ (prev t 0) 1)
      summe (+ (prev summe 0) t)]
  summe)
```

Nennt eine Stelle einen Aufruf, geht auch mit, was in seinen Argumenten steht. `summe` bekommt den Namen `s`, und `zaehler` darin zählt weiter:

```fuga clean value=1,3,15,37
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(defop summe [(x Int)] -> Int (let [m (+ (prev m 0) x)] m))
(+ 0 (summe (zaehler 1)))
;; === swap 2
(Moved [main summe] [main s])
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(defop summe [(x Int)] -> Int (let [m (+ (prev m 0) x)] m))
(let [s (summe (zaehler 10))] (+ 0 s))
```

Ebenso, wenn dabei ein anderer Operator daraus wird. Das äußere `summe` ist jetzt `doppelt` und behält seinen Stand; das innere, das sein Argument rechnet, seinen:

```fuga clean value=1,3,11,23
(defop summe [(x Int)] -> Int (let [m (+ (prev m 0) x)] m))
(+ 0 (summe (summe 1)))
;; === swap 2
(Moved [main (summe 1)] [main d])
(defop summe [(x Int)] -> Int (let [m (+ (prev m 0) x)] m))
(defop doppelt [(x Int)] -> Int (let [m (+ (prev m 0) (* 2 x))] m))
(let [d (doppelt (summe (+ 1 1)))] (+ 0 d))
```

Das Genannte ist das Genannte, auch wo der neue Ausdruck darin noch einmal hat, was vorher allein dastand. Der Zuordnungshinweis nennt das äußere `every-when`; es hält 1 weiter, und das innere ist neu. Ginge der gehaltene Wert an das innere, das genauso geschrieben ist, holte das äußere seinen neu, und in Tick 3 käme 1104 heraus:

```fuga clean value=2,3,1004,1005
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t 0) 1)]
  (+ t (every-when (= t 1) (zaehle))))
;; === swap 2
(Moved [main every-when] [main h])
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t 0) 1)
      h (every-when false (+ 100 (every-when (= t 1) (zaehle))))]
  (+ 1000 (+ t h)))
```

Darin gelten die übrigen Sätze: Was der neue Ausdruck nicht mehr hat, ist verloren ([[SWAP-12]]). Aus `x` wird `y`, und die Zelle `n` darin fällt weg; der Swap wird abgelehnt:

```fuga clean value=1,2,3,4
(let [x (let [n (+ (prev n 0) 1)] n)] x)
;; === swap 2
(Moved [main x] [main y])
(let [y (let [m 5] m)] y)
```

Heißt sie darin nur anders, braucht sie einen eigenen; mit ihm zählt sie weiter. Liegt so ein Genanntes in einem anderen, gilt für das, was darin steht, das innere:

```fuga clean value=1,2,12,22
(let [x (let [n (+ (prev n 0) 1)] n)] x)
;; === swap 2
(Moved [main x] [main y])
(Moved [main x n] [main y m])
(let [y (let [m (+ (prev m 0) 10)] m)] y)
```

Eine Bindung und der Aufruf, der ihr ganzer Wert ist, sind zweierlei: `licht` heißt jetzt `lampe`, und der Aufruf darin bekommt den Namen `weich1`. In welcher Reihenfolge die beiden dastehen, ist gleich:

```fuga finding=W-HINWEIS-39@2,W-HINWEIS-39@8 value=4.0,6.0,14.0,15.0
(defop weich [(ziel Float)] -> Float
  (let [s (+ (* 0.5 (prev s 0.0)) (* 0.5 ziel))] s))
(let [licht (weich 8.0)] licht)
;; === swap 2
(Moved [main licht] [main lampe])
(Moved [main licht weich] [main weich1])
(defop weich [(ziel Float)] -> Float
  (let [s (+ (* 0.5 (prev s 0.0)) (* 0.5 ziel))] s))
(let [weich1 (weich 8.0)
      lampe (* 2.0 weich1)]
  lampe)
```

Ebenso, wo das äußere Genannte zuerst dasteht und das innere eine Form nennt, hier das `every-when`, das der ganze Wert von `b` ist. Es heißt jetzt `roh`, und der Wert, den es hält, geht mit:

```fuga clean value=5,5,105,105
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (* 5 t))]
  b)
;; === swap 2
(Moved [main b] [main x])
(Moved [main b every-when] [main roh])
(let [t (+ (prev t 0) 1)
      roh (every-when (= t 1) (* 5 t))
      x (+ 100 roh)]
  x)
```

Ist es nur ein Teil des Werts, gilt dasselbe:

```fuga clean value=6,6,105,105
(let [t (+ (prev t 0) 1)
      b (+ 1 (every-when (= t 1) (* 5 t)))]
  b)
;; === swap 2
(Moved [main b] [main x])
(Moved [main b every-when] [main roh])
(let [t (+ (prev t 0) 1)
      roh (every-when (= t 1) (* 5 t))
      x (+ 100 roh)]
  x)
```

Auch wo eine Form im Argument eines Aufrufs steht und beide einen Namen bekommen:

```fuga clean value=5,10,150,200
(defop f [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [b (f (every-when (entered?) 5))] b)
;; === swap 2
(Moved [main b f] [main u])
(Moved [main b every-when] [main v])
(defop f [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [v (every-when (entered?) 5) u (f v) b (* 10 u)] b)
```

Nennt das innere den Namen eines Elements oder einen Eingang, die hinter einem `for-each` oder einem Aufruf liegen, auch:

```fuga clean value=[1|2],[1|2],[1|2],[1|2]
(let [t (+ (prev t 0) 1)
      b (for-each [v [t (* 2 t)]] (- v (prev v 0)))]
  b)
;; === swap 2
(Moved [main b] [main x])
(Moved [main b for-each v] [main x for-each w])
(let [t (+ (prev t 0) 1)
      x (for-each [w [t (* 2 t)]] (- w (prev w 0)))]
  x)
```

```fuga clean value=2,2,2,2
(defop g [(s Int)] -> Int (- s (prev s 0)))
(let [t (+ (prev t 0) 1)
      b (g (* 2 t))]
  b)
;; === swap 2
(Moved [main b] [main x])
(Moved [main b g s] [main x g r])
(defop g [(r Int)] -> Int (- r (prev r 0)))
(let [t (+ (prev t 0) 1)
      x (g (* 2 t))]
  x)
```

Auch was ein `hold-when` hält, geht mit, obwohl der Text seiner Zelle keinen Namen gibt; vertauscht der Swap die beiden dabei, findet jedes seines ([[SWAP-19]]):

```fuga clean value=0,2,6,8,110,112
(let [t (+ (prev t 0) 1) x (+ (hold-when (> t 1) t :init 0) (hold-when (> t 2) t :init 0))] x)
;; === swap 4
(Moved [main x] [main y])
(let [t (+ (prev t 0) 1) y (+ (hold-when (> t 2) t :init 0) (hold-when (> t 1) t :init 0))] (+ 100 y))
```

```fuga clean value=1,2,30,0,10
(defop schritt [(s Int)] -> Int
  (let [n (+ (prev n 0) s)] (mod n 4)))
(let [licht (schritt 1)] licht)
;; === swap 2
(Moved [main licht schritt] [main roh])
(Moved [main licht] [main lampe])
(defop schritt [(s Int)] -> Int
  (let [n (+ (prev n 0) s)] (mod n 4)))
(let [roh (schritt 1)
      lampe (* 10 roh)]
  lampe)
```

Was der ganze Wert einer Bindung hält, geht mit ihr, wo immer ihr `let` jetzt steht:

```fuga clean value=10,10,110,110
(let [t (+ (prev t 0) 1)
      x (every-when (= t 1) (* 10 t))]
  x)
;; === swap 2
(Moved [main x] [main y])
(let [t (+ (prev t 0) 1)]
  (+ 100 (let [y (every-when (= t 1) (* 10 t))] y)))
```

Das innere gilt auch, wenn das äußere über den Aufruf genannt ist und das innere im `defop` beginnt ([[SWAP-47]]):

```fuga clean value=2,4,24,44
(defop z [(s Int)] -> Int
  (let [k (* 2 (let [n (+ (prev n 0) s)] n))] k))
(let [a (z 1)] a)
;; === swap 2
(Moved [main a z k] [main a z doppelt])
(Moved [z k n] [z doppelt m])
(defop z [(s Int)] -> Int
  (let [doppelt (* 2 (let [m (+ (prev m 0) (* 10 s))] m))] doppelt))
(let [a (z 1)] a)
```

Nennt er einen Aufruf, ist es dieser und nicht einer, der darin steht. `(z 1)` ist jetzt das äußere `z` in `(z (z 1))`; das innere ist neu, obwohl es so geschrieben ist wie das alte:

```fuga clean value=1,2,3,5
(defop z [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [a (z 1)] a)
;; === swap 2
(Moved [main a z] [main a (z 1)])
(defop z [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [a (z (z 1))] a)
```

Ebenso in jeder Instanz und jedem Element. Der zweite Aufruf von `w` in `k` heißt jetzt `eins` und steht vor dem ersten:

```fuga clean value=303,606,3564,6534
(defop w [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(defop z [] -> Int
  (fold 0 (for-each [x [1 2]] (let [k (+ (w x) (w (* 100 x)))] k))
    (fn [a b] (+ a b))))
(let [a (z)] a)
;; === swap 2
(Moved [main a z for-each k] [main a z for-each diff])
(Moved [z for-each k (w 2)] [z for-each diff eins])
(defop w [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(defop z [] -> Int
  (fold 0 (for-each [x [1 2]] (let [diff (let [eins (w (* 1000 x))] (- eins (w (* 10 x))))] diff))
    (fn [a b] (+ a b))))
(let [a (z)] a)
```
