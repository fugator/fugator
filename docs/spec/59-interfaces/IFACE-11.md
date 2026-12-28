---
type: rule
id: IFACE-11
title: "Welche Instanz ein Aufruf nimmt"
status: decided
diagnostic: E-TYP-12
decisions:
  - "[[ADR-0063]]"
  - "[[ADR-0150]]"
implementation: "`where_holds` und `Method` in [[59-interfaces]]; den Befund gibt [[IFACE-01]]"
---
# IFACE-11 Welche Instanz ein Aufruf nimmt

> Ein Aufruf einer Methode nimmt die Instanz für den Typ an der Stelle des Typparameters; gibt es keine, ist es `E-TYP-12`.

N14 zu P9 ([[ADR-0063]]). An `t` stehen hier zwei `Float`; der Wert ist 1.5:

```fuga clean value=1.5
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(mischen 1.0 2.0)
```

An `t` wird kein `Float` erwartet, die Literale sind also `Int` ([[NUM-08]]), und es gibt keine Instanz `(Mischen Int)`:

```fuga finding=E-TYP-12@3
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(mischen 1 2)
```

```fuga finding=E-TYP-12@3
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(mischen true false)
```

Mit zwei Instanzen nimmt jeder Aufruf die für seinen Typ; der Wert ist 3.0:

```fuga clean value=3.0
(definterface Groesse [t] (groesse [(x t)] -> Float))
(instance Groesse Float (groesse [x] x))
(instance Groesse Int (groesse [x] 1.0))
(+ (groesse 2.0) (groesse 3))
```

Steht an `t` eine Liste aus Literalen ohne Punkt, ist ihr Typ `(List Int)`, sobald [[NUM-08]] die Literale zu `Int` macht, und der Aufruf nimmt die Instanz für diesen Typ; der Wert ist 2:

```fuga clean value=2
(definterface Zaehlen [t] (zaehlen [(a t)] -> Int))
(instance Zaehlen (List Int) (zaehlen [a] 2))
(zaehlen (list 1))
```

Eine Instanz für einen Record des Programms; der Wert ist 0.5:

```fuga clean value=0.5
(definterface Groesse [t] (groesse [(x t)] -> Float))
(defrecord Punkt (x Float))
(instance Groesse Punkt (groesse [p] p.x))
(groesse (Punkt :x 0.5))
```

Als Funktionswert nimmt der Name die Instanz für den Typ, den sein Gebrauch festlegt; hier halbiert `halb` zweimal, und der Wert ist 0.25:

```fuga clean value=0.25
(definterface Teilen [t] (halb [(x t)] -> t))
(instance Teilen Float (halb [x] (/ x 2.0)))
(defop zweimal [(f (Fn [Float] Float)) (x Float)] -> Float (f (f x)))
(zweimal halb 1.0)
```

Legt der Gebrauch einen Typ fest, für den es keine Instanz gibt, ist das `E-TYP-12` in der Zeile des Namens, ob ein `fold` die Methode aufruft oder ein Name, an den sie gebunden ist:

```fuga finding=E-TYP-12@3
(definterface Summe [t] (summe [(x t) (y t)] -> t))
(instance Summe Int (summe [n m] (+ n m)))
(fold 0.0 [1.0 2.0] summe)
```

```fuga finding=E-TYP-12@4
(definterface Mass [t] (mass [(x t)] -> Int))
(instance Mass Int (mass [n] n))
(for-each [x [1.5 2.5]]
  (let [f mass]
    (f x)))
```

Mit `Int` gibt es sie:

```fuga clean value=3
(definterface Summe [t] (summe [(x t) (y t)] -> t))
(instance Summe Int (summe [n m] (+ n m)))
(fold 0 [1 2] summe)
```

Im Körper eines generischen `defop` nimmt der Aufruf die Instanz für den Typ, den der Aufruf des `defop` festlegt ([[IFACE-03]]); der Wert ist 1.5:

```fuga clean value=1.5
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(defop mitte [(x t) (y t)] -> t :where [(Mischen t)] (mischen x y))
(mitte 1.0 2.0)
```

Ebenso über zwei generische `defop`; der Wert ist 1.0:

```fuga clean value=1.0
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(defop mitte [(x t) (y t)] -> t :where [(Mischen t)] (mischen x y))
(defop glatt [(x t)] -> t :where [(Mischen t)] (mitte x x))
(glatt 1.0)
```

Ebenso in jedem Element eines `for-each` im Körper, auch in einem inneren und über einen zweiten generischen `defop`:

```fuga clean value=[2|3]
(definterface Hoch [s] (hoch [(x s)] -> s))
(instance Hoch Int (hoch [x] (+ x 1)))
(instance Hoch Float (hoch [x] (+ x 0.5)))
(defop alle [(xs (List s))] -> (List s) :where [(Hoch s)]
  (for-each [x xs] (hoch x)))
(alle [1 2])
```

```fuga clean value=[1.5|2.5]
(definterface Hoch [s] (hoch [(x s)] -> s))
(instance Hoch Int (hoch [x] (+ x 1)))
(instance Hoch Float (hoch [x] (+ x 0.5)))
(defop einmal [(y t)] -> t :where [(Hoch t)] (hoch y))
(defop alle [(xs (List s))] -> (List s) :where [(Hoch s)]
  (for-each [x xs] (fold x (for-each [y [1]] (einmal x)) (fn [a b] b))))
(alle [1.0 2.0])
```

Ruft ein solcher `defop` sich selbst auf, legt auch das den Typ fest: Im inneren Aufruf von `g` steht an `t` ein `Bool`, und der Wert ist 2:

```fuga clean value=2
(definterface N [t] (m [(a t)] -> Int))
(instance N Float (m [a] 1))
(instance N Bool (m [a] 2))
(defop g [(x t) (n Int)] -> Int :where [(N t)] (if (< n 1) (m x) (g true (- n 1))))
(g 1.5 1)
```

Ebenso, wenn er sich über einen anderen aufruft. `g` gibt `h` ein `Bool`, `h` gibt `g` ein `Float`, und der Letzte rechnet:

```fuga clean value=[1|20|1|20]
(definterface N [t] (m [(a t)] -> Int))
(instance N Float (m [a] 1))
(instance N Bool (m [a] 2))
(defop g [(x t) (n Int)] -> Int :where [(N t)] (if (< n 1) (m x) (h true (- n 1))))
(defop h [(x t) (n Int)] -> Int :where [(N t)] (if (< n 1) (* 10 (m x)) (g 1.5 (- n 1))))
[(g 1.5 0) (g 1.5 1) (g true 2) (g true 3)]
```

Fehlt die Instanz für den Typ, den der Aufruf eines solchen `defop` festlegt, fehlt sie seiner Methode; das ist ebenso `E-TYP-12`, am Aufruf:

```fuga finding=E-TYP-12@4
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(defop mitte [(x t) (y t)] -> t :where [(Mischen t)] (mischen x y))
(mitte 1 2)
```

Ein solcher `defop` als Funktionswert nimmt die Instanz für den Typ, den der Gebrauch seines Namens festlegt; sein Name liest dort, wo er steht ([[FN-16]]); hier legt `zweimal` `Float` fest, und der Wert ist 1.0:

```fuga clean value=1.0
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(defop mitte [(x t)] -> t :where [(Mischen t)] (mischen x x))
(defop zweimal [(f (Fn [Float] Float)) (x Float)] -> Float (f (f x)))
(zweimal mitte 1.0)
```

Legt der Gebrauch `Int` fest, fehlt die Instanz; das ist `E-TYP-12` in der Zeile des Namens:

```fuga finding=E-TYP-12@5
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(defop mitte [(x t)] -> t :where [(Mischen t)] (mischen x x))
(defop zweimal [(f (Fn [Int] Int)) (x Int)] -> Int (f (f x)))
(zweimal mitte 1)
```

Hat die Methode weitere Typvariablen, wählen die nicht mit. Hier steht für `x` ein `Int`, für `y` ein `Float`; der Aufruf nimmt die Instanz für `Int`, und was in der für `Float` steht, geht den GPU-Körper nichts an ([[GPU-41]]):

```fuga clean value=1x1x1[2.0]
(definterface Hell [x] (hell [(t x) (u y)] -> Float))
(instance Hell Float (hell [x y] (if (= "a" "b") 1.0 x)))
(instance Hell Int (hell [x y] 2.0))
(generate (vox 1 1 1) (fn [p] (hell 1 1.0)))
```

```fuga finding=E-GPU-04@4
(definterface Hell [x] (hell [(t x) (u y)] -> Float))
(instance Hell Float (hell [x y] (if (= "a" "b") 1.0 x)))
(instance Hell Int (hell [x y] 2.0))
(generate (vox 1 1 1) (fn [p] (hell 1.0 1)))
```

Auf den Namen der Typvariable kommt es an, nicht auf ihre Stelle. Sie kann hinter einer weiteren stehen oder nur im Ergebnis:

```fuga clean value=1x1x1[2.0]
(definterface Hell [y] (hell [(t x) (u y)] -> Float))
(instance Hell Float (hell [x y] (if (= "a" "b") 1.0 y)))
(instance Hell Int (hell [x y] 2.0))
(generate (vox 1 1 1) (fn [p] (hell 1.0 1)))
```

```fuga clean value=1x1x1[2.0]
(definterface Null [x] (null [(u y)] -> x))
(instance Null Float (null [y] (if (= "a" "b") 1.0 0.0)))
(instance Null Int (null [y] 2))
(generate (vox 1 1 1) (fn [p] (float (null 1.0))))
```

Auch in einer Island mit `:replicate :exact` zählt nur die Instanz, die der Aufruf nimmt ([[NATIVE-33]]):

```fuga clean open=native-code
(defnative rausche [(x Float)] -> Float :crate "fugator-test" :symbol "rausche")
(definterface Hell [x] (hell [(t x) (u y)] -> Float))
(instance Hell Float (hell [x y] (rausche x)))
(instance Hell Int (hell [x y] 2.0))
(defisland welt :tick 120 :replicate :exact :out [(wert Float :init 0.0)]
  (send (hell 1 1.0) -> wert))
(port welt wert)
```

```fuga finding=E-EXAKT-02@6 open=native-code
(defnative rausche [(x Float)] -> Float :crate "fugator-test" :symbol "rausche")
(definterface Hell [x] (hell [(t x) (u y)] -> Float))
(instance Hell Float (hell [x y] (rausche x)))
(instance Hell Int (hell [x y] 2.0))
(defisland welt :tick 120 :replicate :exact :out [(wert Float :init 0.0)]
  (send (hell 1.0 1) -> wert))
(port welt wert)
```

Ebenso, wo der Aufruf in einem generischen `defop` steht, und beim Namen der Methode als Funktionswert:

```fuga clean value=1x1x1[2.0]
(definterface Hell [x] (hell [(t x) (u y)] -> Float))
(instance Hell Float (hell [x y] (if (= "a" "b") 1.0 x)))
(instance Hell Int (hell [x y] 2.0))
(defop ruf [(a t) (b w)] -> Float :where [(Hell t)] (hell a b))
(generate (vox 1 1 1) (fn [p] (ruf 1 1.0)))
```

```fuga clean value=1x1x1[2.0]
(definterface Hell [x] (hell [(t x) (u y)] -> Float))
(instance Hell Float (hell [x y] (if (= "a" "b") 1.0 x)))
(instance Hell Int (hell [x y] 2.0))
(defop an [(f (Fn [Int Float] Float))] -> Float (f 1 1.0))
(generate (vox 1 1 1) (fn [p] (an hell)))
```

Steht ein Loch für `x`, bleibt offen, welche Instanz der Aufruf nimmt, was auch für `y` steht; steht es für `y`, ist sie gewählt ([[HOLE-03]]):

```fuga clean unfinished=4
(definterface Hell [x] (hell [(t x) (u y)] -> Float))
(instance Hell Float (hell [x y] (if (= "a" "b") 1.0 x)))
(instance Hell Int (hell [x y] 2.0))
(generate (vox 1 1 1) (fn [p] (hell _ 1.0)))
```

```fuga finding=E-GPU-04@5 unfinished=5
(definterface Hell [x] (hell [(t x) (u y)] -> Float))
(instance Hell Float (hell [x y] (if (= "a" "b") 1.0 x)))
(instance Hell Int (hell [x y] 2.0))
(defop ruf [(a t) (b w)] -> Float :where [(Hell t)] (hell a b))
(generate (vox 1 1 1) (fn [p] (ruf 1.0 _)))
```

Auch neben einem Loch, wenn es für keinen Inhalt eine gibt (N10 in [[ADR-0150]], [[TYPE-35]]). Für ein `(Option …)` gibt es kein `Lerp`, was auch darin steht:

```fuga finding=E-TYP-12@1 unfinished=1
(let [a (Some _)] (mix a a 0.5))
```

Steht das Loch für den ganzen Wert, kann es eine geben:

```fuga clean unfinished=1
(let [a _] (mix a a 0.5))
```
