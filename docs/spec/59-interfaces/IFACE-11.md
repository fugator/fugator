---
type: rule
id: IFACE-11
title: "Welche Instanz ein Aufruf nimmt"
status: decided
diagnostic: E-TYP-12
decisions:
  - "[[ADR-0063]]"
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

Ein Element eines `for-each` ist kein Aufruf ([[EACH-02]]); in ihm gilt, was der Aufruf des `defop` festlegt, auch in einem `for-each` in einem anderen und für die Instanz, die `mix` nimmt ([[IFACE-28]]):

```fuga clean value=[2|3]
(definterface Hoch [s] (hoch [(x s)] -> s))
(instance Hoch Int (hoch [x] (+ x 1)))
(instance Hoch Float (hoch [x] (+ x 0.5)))
(defop alle [(xs (List s))] -> (List s) :where [(Hoch s)] (for-each [x xs] (hoch x)))
(alle [1 2])
```

```fuga clean value=[[1.5|2.5]|[1.5|2.5]]
(definterface Hoch [s] (hoch [(x s)] -> s))
(instance Hoch Int (hoch [x] (+ x 1)))
(instance Hoch Float (hoch [x] (+ x 0.5)))
(defop innen [(xs (List s))] -> (List s) :where [(Hoch s)] (for-each [x xs] (hoch x)))
(defop alle [(xs (List s)) (ys (List t))] -> (List (List t)) :where [(Hoch s) (Hoch t)] (for-each [x xs] (innen ys)))
(alle [1 2] [1.0 2.0])
```

```fuga clean value=[3|3]
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] b))
(defop mitten [(xs (List s)) (y s)] -> (List s) :where [(Lerp s)] (for-each [x xs] (mix x y 0.5)))
(for-each [p (mitten [(Stufe :n 1) (Stufe :n 2)] (Stufe :n 3))] p.n)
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
