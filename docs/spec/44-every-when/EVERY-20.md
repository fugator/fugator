---
type: rule
id: EVERY-20
title: "Wann ein every-when-Körper geändert ist"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "`changed` ([[69-swap]]) vergleicht den Code des Körpers in beiden Fassungen, mit dem Code jedes `defop`, jeder `fn` und jeder Methode, die er mit Namen aufruft, auch über diese (`code_at`), Aufruf für Aufruf; von einer Methode zählt die Instanz, die der Aufruf nimmt ([[IFACE-11]]); was nur ein Eingang wie `x` rechnet oder ein Name, den er nur liest, zählt nicht"
---
# EVERY-20 Wann ein every-when-Körper geändert ist

> Ein `every-when`-Körper ist nach einem Swap geändert, wenn der Swap seinen Code ändert: ihn selbst, seine Literale oder etwas, das er aufruft.

Aus F5, Antwort A ([[ADR-0074]], Satz N57), nach kern 7 Nr. 14 und 20. F5, Zeile A: Der Swap ändert den Code von `x`, nicht den des Körpers; der Körper läuft in Tick 3 nicht:

```fuga clean value=10,10,10,10,25,25
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) x)]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      x (* t t)
      h (every-when (= t 5) x)]
  h)
```

Ruft der Körper einen Operator, dessen Code sich ändert, ist er geändert, und er läuft in Tick 3:

```fuga clean value=20,20,30,30,50,50
(defop doppelt [(x Int)] -> Int (* 2 x))
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) (doppelt (* 10 t)))]
  h)
;; === swap 2
(defop doppelt [(x Int)] -> Int (* 1 x))
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) (doppelt (* 10 t)))]
  h)
```

Auch wo der Körper ein `|>` ist, zählen die Aufrufe darin ([[DEFOP-31]]):

```fuga clean value=3,3,3,13,13,13
(defop f [(a Int)] -> Int (* 2 a))
(let [t (+ (prev t 0) 1)
      v (every-when (= t 1) (|> 1 (f) (+ 1)))]
  v)
;; === swap 3
(defop f [(a Int)] -> Int (* 12 a))
(let [t (+ (prev t 0) 1)
      v (every-when (= t 1) (|> 1 (f) (+ 1)))]
  v)
```

Ebenso eine `fn`, die er mit ihrem Namen aufruft:

```fuga clean value=2,2,9,9,15,15
(let [t (+ (prev t 0) 1)
      f (fn [y] (* 2 y))
      h (every-when (= t 5) (f t))]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      f (fn [y] (* 3 y))
      h (every-when (= t 5) (f t))]
  h)
```

Liest der Körper den Namen einer `fn` nur, ruft er sie nicht auf, und er läuft in Tick 3 nicht:

```fuga clean value=1,1,1,1,5,5
(let [t (+ (prev t 0) 1)
      f (fn [y] (mod y 2))
      h (every-when (= t 5) (let [g f] t))]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      f (fn [y] (mod y 3))
      h (every-when (= t 5) (let [g f] t))]
  h)
```

Eine `fn`, die der Körper nicht aufruft, zählt auch neben einem Aufruf nicht:

```fuga clean value=2,2,2,2,2
(let [t (+ (prev t 0) 1)
      f (fn [y] (* 3 y))
      g (fn [y] (* 2 y))]
  (every-when (= t 1) (g t)))
;; === swap 3
(let [t (+ (prev t 0) 1)
      f (fn [y] (* 4 y))
      g (fn [y] (* 2 y))]
  (every-when (= t 1) (g t)))
```

Ruft der Körper eine Methode, zählt die Instanz, die der Aufruf nimmt ([[IFACE-11]]). Der Swap ändert die für `Int`; der Körper läuft in Tick 4 und gibt 10:

```fuga clean value=5,5,5,10,10
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] n))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (stufe 5)))
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] (* 2 n)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (stufe 5)))
```

Ändert der Swap die Instanz für `Float`, ist es kein Code, den der Körper aufruft. Er läuft in Tick 4 nicht; liefe er, gäbe er 20:

```fuga clean value=5,5,5,5,5
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] n))
(instance Stufe Float (stufe [n] n))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (stufe (* 5 t))))
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] n))
(instance Stufe Float (stufe [n] (* 2.0 n)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (stufe (* 5 t))))
```

Ebenso eine andere Methode derselben Instanz:

```fuga clean value=5,5,5,5,5
(definterface Stufe [t] (stufe [(x t)] -> t) (hoch [(x t)] -> t))
(instance Stufe Int (stufe [n] n) (hoch [n] (+ n 1)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (stufe (* 5 t))))
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> t) (hoch [(x t)] -> t))
(instance Stufe Int (stufe [n] n) (hoch [n] (+ n 2)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (stufe (* 5 t))))
```

In einem generischen `defop` legt der Aufruf des `defop` den Typ fest, also hat jede seiner Instanzen ihre eigene Antwort. Der Swap ändert die Methode für `Bool`: Der Körper im zweiten `(halte …)` läuft in Tick 4, der im ersten nicht. Dass der Körper die Methode über eine `fn` aufruft, ändert daran nichts:

```fuga clean value=[5|100],[5|100],[5|100],[5|400],[5|400]
(definterface Stufe [t] (stufe [(x t)] -> Int))
(instance Stufe Int (stufe [n] n))
(instance Stufe Bool (stufe [b] (if b 100 200)))
(defop halte [(x s)] -> Int :where [(Stufe s)]
  (let [f (fn [] (stufe x))]
    (every-when false (f))))
(let [t (+ (prev t 0) 1)]
  [(halte (* 5 t)) (halte (< t 3))])
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> Int))
(instance Stufe Int (stufe [n] n))
(instance Stufe Bool (stufe [b] (if b 300 400)))
(defop halte [(x s)] -> Int :where [(Stufe s)]
  (let [f (fn [] (stufe x))]
    (every-when false (f))))
(let [t (+ (prev t 0) 1)]
  [(halte (* 5 t)) (halte (< t 3))])
```

Kommt mit dem Swap eine Definition davor, ändert das am Code des Körpers nichts:

```fuga clean value=[5|100],[5|100],[5|100],[5|400],[5|400]
(definterface Stufe [t] (stufe [(x t)] -> Int))
(instance Stufe Int (stufe [n] n))
(instance Stufe Bool (stufe [b] (if b 100 200)))
(defop halte [(x s)] -> Int :where [(Stufe s)]
  (let [f (fn [] (stufe x))]
    (every-when false (f))))
(let [t (+ (prev t 0) 1)]
  [(halte (* 5 t)) (halte (< t 3))])
;; === swap 3
(defop neu [] -> Int 1)
(definterface Stufe [t] (stufe [(x t)] -> Int))
(instance Stufe Int (stufe [n] n))
(instance Stufe Bool (stufe [b] (if b 300 400)))
(defop halte [(x s)] -> Int :where [(Stufe s)]
  (let [f (fn [] (stufe x))]
    (every-when false (f))))
(let [t (+ (prev t 0) 1)]
  [(halte (* 5 t)) (halte (< t 3))])
```

Auch in jedem Element eines `for-each`:

```fuga clean value=[1|2],[1|2],[1|2],[2|4],[2|4]
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] n))
(defop halte [(x s)] -> s :where [(Stufe s)]
  (every-when false (stufe x)))
(for-each [i [1 2]] (halte i))
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] (* 2 n)))
(defop halte [(x s)] -> s :where [(Stufe s)]
  (every-when false (stufe x)))
(for-each [i [1 2]] (halte i))
```

Eine Methode ruft selbst auf, was in ihr steht. Hier ruft die für `Float` die für `Int` auf, und nur diese ändert der Swap:

```fuga clean value=5.0,5.0,5.0,50.0,50.0
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] n))
(instance Stufe Float (stufe [n] (if (= (stufe 1) 1) n (* 10.0 n))))
(every-when false (stufe 5.0))
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] (* 2 n)))
(instance Stufe Float (stufe [n] (if (= (stufe 1) 1) n (* 10.0 n))))
(every-when false (stufe 5.0))
```

Wandert ein `defop` in ein anderes Modul, bleibt „sein Code […] unverändert, solange seine Namen dasselbe meinen“ (Dokument des Pakets, P15; [[ADR-0074]]). `summe` meint in `zeug` dasselbe `plus` wie vorher, und der Körper läuft nicht:

```fuga clean value=3,3,3,3,3
(defop plus [(a Int)] -> Int (+ a 1))
(defop summe [(a Int)] -> Int (+ a (plus 0)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (summe 1))))
;; === swap 3
(module haupt)
(use zeug)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (summe 1))))
;; ---
(module zeug)
(defop plus [(a Int)] -> Int (+ a 1))
(defop summe [(a Int)] -> Int (+ a (plus 0)))
```

Hier meint es nach dem Umzug ein anderes, und der Körper läuft in Tick 4:

```fuga clean value=3,3,3,15,15
(module haupt)
(use a)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (summe 1))))
;; ---
(module a)
(use b)
(defop summe [(a Int)] -> Int (+ a (plus 0)))
;; ---
(module b)
(defop plus [(a Int)] -> Int (+ a 1))
;; === swap 3
(module haupt)
(use b)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (summe 1))))
;; ---
(module b)
(use c)
(defop summe [(a Int)] -> Int (+ a (plus 0)))
(defop noch [] -> Int (plus 1))
;; ---
(module c)
(defop plus [(a Int)] -> Int (+ a 10))
```

Ein `:where` ruft nichts auf. `eins` verlangt `Stufe` und benutzt keine seiner Methoden:

```fuga clean value=1,1,1,1,1
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] n))
(defop eins [(x s)] -> Int :where [(Stufe s)] 1)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (* t (eins 5))))
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] (* 2 n)))
(defop eins [(x s)] -> Int :where [(Stufe s)] 1)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (* t (eins 5))))
```

Es zählt, was jeder Aufruf für sich nimmt. Hier tauschen zwei Instanzen ihre Körper, und der Körper läuft in Tick 4:

```fuga clean value=[1|2],[1|2],[1|2],[2|1],[2|1]
(definterface Stufe [t] (stufe [(x t)] -> Int))
(instance Stufe Int (stufe [x] 1))
(instance Stufe Bool (stufe [x] 2))
(every-when false [(stufe 5) (stufe true)])
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> Int))
(instance Stufe Int (stufe [x] 2))
(instance Stufe Bool (stufe [x] 1))
(every-when false [(stufe 5) (stufe true)])
```

Ebenso, wenn zwei `fn` es tun:

```fuga clean value=[1|2],[1|2],[1|2],[2|1],[2|1]
(let [f (fn [x] 1)
      g (fn [x] 2)]
  (every-when false [(f 0) (g 0)]))
;; === swap 3
(let [f (fn [x] 2)
      g (fn [x] 1)]
  (every-when false [(f 0) (g 0)]))
```

Meint derselbe Name nach dem Swap keine `fn` mehr, sondern etwas, das eine gibt, ist es auch nicht mehr dieselbe:

```fuga clean value=1,1,1,2,2
(let [f (fn [x] 1)]
  (every-when false (f 0)))
;; === swap 3
(let [g (fn [x] 2)
      f g]
  (every-when false (f 0)))
```

Und wenn an den Aufrufen durch den Swap andere Typen stehen und jeder deshalb eine andere Instanz nimmt, auch über einen Operator:

```fuga clean value=[1|2],[1|2],[1|2],[2|1],[2|1]
(definterface Stufe [t] (stufe [(x t)] -> Int))
(instance Stufe Int (stufe [x] 1))
(instance Stufe Bool (stufe [x] 2))
(defop g [(x s)] -> Int :where [(Stufe s)] (stufe x))
(let [a 5 b true]
  (every-when false [(g a) (g b)]))
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> Int))
(instance Stufe Int (stufe [x] 1))
(instance Stufe Bool (stufe [x] 2))
(defop g [(x s)] -> Int :where [(Stufe s)] (stufe x))
(let [a true b 5]
  (every-when false [(g a) (g b)]))
```

Gibt der Körper den Namen der Methode nur weiter, ruft er sie nicht auf:

```fuga clean value=1,1,1,1,1
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] n))
(defop ohne [(f (Fn [Int] Int)) (n Int)] -> Int n)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (ohne stufe t)))
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] (* 2 n)))
(defop ohne [(f (Fn [Int] Int)) (n Int)] -> Int n)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (ohne stufe t)))
```

Mischt der Körper zwei Werte mit `lerp` oder `mix`, ruft er die Instanz von `Lerp` auf, die für sie gilt ([[IFACE-28]]), hier die am Feld `s`:

```fuga clean value=1,1,1,2,2
(defrecord Stufe (n Int))
(defrecord B (s Stufe))
(instance Lerp Stufe (lerp [a b w] a))
(derive Lerp B)
(let [m (every-when false (mix (B :s (Stufe :n 1)) (B :s (Stufe :n 2)) 0.5))]
  m.s.n)
;; === swap 3
(defrecord Stufe (n Int))
(defrecord B (s Stufe))
(instance Lerp Stufe (lerp [a b w] b))
(derive Lerp B)
(let [m (every-when false (mix (B :s (Stufe :n 1)) (B :s (Stufe :n 2)) 0.5))]
  m.s.n)
```

Ebenso an jedem Texel eines Rasters ([[FADE-52]]). Der Körper braucht das Raster nicht, aber der Aufruf steht in seinem Code; er läuft in Tick 4 und gibt 4:

```fuga clean value=1,1,1,4,4 size=2x1
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] a))
(defop mitte [(a s) (b s)] -> s :where [(Lerp s)] (lerp a b 0.5))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (let [r (mitte (fill (rel 1.0) (Stufe :n 1)) (fill (rel 1.0) (Stufe :n 2)))] t)))
;; === swap 3
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] b))
(defop mitte [(a s) (b s)] -> s :where [(Lerp s)] (lerp a b 0.5))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (let [r (mitte (fill (rel 1.0) (Stufe :n 1)) (fill (rel 1.0) (Stufe :n 2)))] t)))
```

Ruft er nach dem Swap eine Instanz nicht mehr auf, die er davor aufrief, ist er auch geändert, obwohl sein Text derselbe ist. Hier mischt `mix` erst zwei Stufen und dann zwei Zahlen:

```fuga clean value=1,1,1,4,4
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] a))
(let [t (+ (prev t 0) 1)
      x (Stufe :n 1)]
  (every-when (= t 1) (let [m (mix x x 0.5)] t)))
;; === swap 3
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] a))
(let [t (+ (prev t 0) 1)
      x 1.0]
  (every-when (= t 1) (let [m (mix x x 0.5)] t)))
```

Ein generischer `defop` kann sich mit immer größeren Typen aufrufen, hier mit einem Paar aus dem, was er bekam. An einem Paar mischt `lerp` jeden Teil mit dessen Instanz ([[DATA-07]]):

```fuga clean value=1,1,1,4,4
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] a))
(defop tief [(x s) (n Int)] -> Int :where [(Lerp s)]
  (if (< n 1) 0 (tief (pair (lerp x x 0.5) x) (- n 1))))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (tief (pair (Stufe :n 1) (Stufe :n 2)) 2))))
;; === swap 3
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] b))
(defop tief [(x s) (n Int)] -> Int :where [(Lerp s)]
  (if (< n 1) 0 (tief (pair (lerp x x 0.5) x) (- n 1))))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ t (tief (pair (Stufe :n 1) (Stufe :n 2)) 2))))
```
