---
type: rule
id: TYPE-22
title: "Ein Name mit zwei Typen"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`meet` in [[54-types]]"
---
# TYPE-22 Ein Name mit zwei Typen

> Passt ein Gebrauch eines Namens zu dessen Ausdruck, aber nicht zu einem Gebrauch, der im Text davor steht, bekommt er `E-TYP-10`, und der Name behält den Typ der früheren.

Satz S2c zu P2 ([[ADR-0109]]). `(f 1)` macht aus `x` ein `Int`, und jeder weitere Gebrauch trifft darauf:

```fuga finding=E-TYP-10@3,E-TYP-10@4
(let [f (fn [x] 1)]
  (+ (f 1)
     (+ (f true)
        (f false))))
```

Was davor steht, sagt der Text. Das `f` am Kopf in Zeile 2 steht vor dem `f` in seinem Argument, und der Befund steht an diesem:

```fuga finding=E-TYP-10@3
(let [f (fn [x] 1)]
  (f
    (count [(f true)])))
```

Passt ein Gebrauch schon zum Ausdruck des Namens nicht, sagt [[TYPE-24]] den Code:

```fuga finding=E-TYP-09@1
(let [n 1.5] (mod n 2))
```

Jeder Gebrauch, der nicht zum ersten passt, bekommt seinen Befund, hier an `e` in Zeile 4 und 5; dass `e` kein `Bool` ist, sagt der Ausdruck selbst:

```fuga finding=E-TYP-06@2,E-TYP-10@4,E-TYP-10@5
(let [e []
      a (if e 1 2)
      b (append e [1])
      c (append e ["x"])
      d (append e [true])]
  1)
```

Ebenso, wo ein `for-each` die leere Liste weitergibt:

```fuga finding=E-TYP-10@3,E-TYP-10@4
(let [e (for-each [x []] x)
      b (append e [1])
      c (append e ["x"])
      d (append e [true])]
  1)
```

Was ein früherer Gebrauch festlegt, bleibt, auch wenn einer dazwischen einen Fehler hat. `(f 1 2)` in Zeile 2 macht aus `y` eine Zahl, und das `not` in Zeile 3 ändert daran nichts:

```fuga finding=E-TYP-09@3,E-TYP-10@4
(let [f (fn [x y] (+ x 1))
      a (f 1 2)
      b (not (f 1 2))
      c (f 1 true)]
  1)
```

Auch ein Fehler an einem anderen Namen ändert daran nichts. `f` ist in Zeile 2 eine Zahl und in Zeile 3 ein `Bool`, und `x` ist eine Zahl, die Zeile 4 aufruft:

```fuga finding=E-TYP-10@3,E-TYP-09@4
(let [f (raise "x")
      x (if true 1 f)
      y (if f 1 2)]
  (x 2))
```

`(sin k)` nimmt ein `Float` oder ein Raster davon ([[LIB-59]]). Dass `append` in Zeile 3 eine Liste will, ändert auch daran nichts, und `true` in Zeile 4 ist keins von beiden:

```fuga finding=E-TYP-07@3,E-TYP-09@4
(let [f (fn [k]
          (pair (sin k)
                (append k [1])))]
  (f true))
```

Ebenso bleibt, was ein Gebrauch festlegt, wenn der Fehler an der Stelle eines anderen steht. `(= k 0.5)` macht aus `k` ein `Float`; falsch ist daran das Zeichen in Zeile 4 ([[SIGN-05]]), und `at` in Zeile 6 will ein `Int`:

```fuga finding=E-TYP-09@4,E-TYP-10@6
(defrecord Bruch (z Int) (n Int))
(defop / [(k Int) (b Bruch)] -> Float 100.0)
(let [k 2
      b (/ k (Bruch :z 1 :n 2))
      a (= k 0.5)
      c (at [1 2] k)]
  b)
```

Oder an einem Aufruf, der im Text davor steht: `(contains? k [])` macht aus `k` eine Liste von Listen. Falsch ist daran `(sum k)`, und die `1` in Zeile 4 ist keine Liste:

```fuga finding=E-TYP-06@2,E-TYP-07@4
(let [f (fn [k]
          (pair (sum k)
                (contains? k [])))]
  (f 1))
```

Hier macht `iterate` aus `k` eine Zahl. Falsch ist `(not k)` in Zeile 2, und der Aufruf mit `1` ist richtig:

```fuga finding=E-TYP-09@2
(let [f (fn [k]
          (pair (not k)
                (+ 1 (iterate k 3 (fn [x i] (* x 0.5))))))]
  (f 1))
```

Oder am `defop`, dem ein `:where` fehlt ([[IFACE-03]]). An `(h x)` ist nichts falsch, und `(h 1)` passt nicht dazu:

```fuga finding=E-TYP-13@1,E-TYP-10@4
(defop g [(x t) (y t)] -> t
  (let [h (fn [a] (mix a a 0.5))
        p (h x)
        q (h 1)]
    p))
(g 1.0 2.0)
```

Welchen Typ ein Aufruf gibt, steht fest, bevor sich die Gebräuche des Parameters treffen; die zwei Raster hier sind zwei Typen eines Namens:

```fuga finding=E-TYP-10@4 size=2x1
(let [a (fill (rel 1.0) 1.0)
      v (generate (rel 1.0) (fn [p] p.uv))
      f (fn [r] v)]
  (f (f a)))
```
