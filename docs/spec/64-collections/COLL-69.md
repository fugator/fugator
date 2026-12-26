---
type: rule
id: COLL-69
title: "Eine Seq an einem Parameter"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "Following und seq_lines in [[64-collections]]; geprüft in [[COLL-13]], [[COLL-65]], [[GPU-41]] und [[GPU-63]]."
---
# COLL-69 Eine `Seq` an einem Parameter

> Ob an einem Parameter eine `Seq` ankommt, leitet der Compiler an jedem Aufruf ab: Kommt eine an, gilt im Körper, was über einer `Seq` gilt, und was dort ein Fehler ist, meldet `check` an dem Aufruf, der sie übergibt.

Satz N15 ([[ADR-0129]]), Karte zu [[NR-89]]. Ein `:key` über einer `Seq` ist `E-SAMMLUNG-06` ([[COLL-13]]); der Operator selbst ist richtig, und mit einer Liste geht er:

```fuga finding=E-SAMMLUNG-06@2
(defop f [(xs (List Int))] -> (List Int) (for-each [x xs :key x] (prev x 0)))
(f (range 2))
```

```fuga clean value=[0|0],[0|1]
(defop f [(xs (List Int))] -> (List Int) (for-each [x xs :key x] (prev x 0)))
(f [0 1])
```

Jeder Aufruf zählt für sich:

```fuga finding=E-SAMMLUNG-06@3
(defop f [(xs (List Int))] -> (List Int) (for-each [x xs :key x] (prev x 0)))
(let [a (f [5 6])
      b (f (range 2))]
  (+ (sum a) (sum b)))
```

Was über einer `Seq` erlaubt ist, bleibt es am Parameter:

```fuga clean value=6
(defop summe [(xs (List Int))] -> Int (sum xs))
(summe (range 4))
```

Geht die Folge durch mehrere Aufrufe, steht der Fehler am ersten, der sie übergibt. Im ersten Programm ist es der Aufruf von `g`, im zweiten der von `f`:

```fuga finding=E-SAMMLUNG-06@3
(defop f [(xs (List Int))] -> (List Int) (for-each [x xs :key x] (prev x 0)))
(defop g [(ys (List Int))] -> (List Int) (f ys))
(g (range 2))
```

```fuga finding=E-SAMMLUNG-06@2
(defop f [(xs (List Int))] -> (List Int) (for-each [x xs :key x] (prev x 0)))
(defop g [(n Int)] -> (List Int) (f (range n)))
(g 2)
```

Ebenso am Parameter eines `fn`, auch wenn er selbst an einen Parameter geht:

```fuga finding=E-SAMMLUNG-08@2
(let [f (fn [xs] (append xs [1]))]
  (f (range 3)))
```

```fuga finding=E-SAMMLUNG-08@1
(defop mit-folge [(g (Fn [(List Int)] (List Int)))] -> (List Int) (g (range 2)))
(mit-folge (fn [xs] (append xs [1])))
```

Auch ein Operator der Sprache übergibt: Hier ist der Zustand im ersten Schritt die `Seq` aus Zeile 1, und der `fold` gibt sie seinem Delegate:

```fuga finding=E-SAMMLUNG-08@1
(fold (range 3)
      [1 2]
      (fn [a x]
        (append a [x])))
```

Liest ein `fn` die `Seq` außerhalb seines Aufrufs, übergibt sein Aufruf sie nicht, und der Fehler steht, wo er entsteht:

```fuga finding=E-SAMMLUNG-08@2
(let [s (range 2)
      f (fn [n] (append s [n]))]
  (f 3))
```

Gibt ein Aufruf eine `Seq`, ist sie auch dort eine, auch wenn er sie selbst bekommen hat:

```fuga finding=E-SAMMLUNG-06@2
(defop folge [(n Int)] -> (List Int) (range n))
(for-each [i (folge 3) :key i] (prev i 0))
```

```fuga finding=E-SAMMLUNG-08@3
(let [s (range 2)
      f (fn [xs] xs)]
  (append (f s) [1]))
```

Ein Default zählt an dem Aufruf, der ihn nimmt:

```fuga finding=E-SAMMLUNG-08@2
(defop f [:xs (xs (List Int) :default (range 2))] -> (List Int) (append xs [1]))
(f)
```

```fuga clean value=[5|1]
(defop f [:xs (xs (List Int) :default (range 2))] -> (List Int) (append xs [1]))
(f :xs [5])
```

In einem Feld ist die Folge gespeichert und eine Liste ([[COLL-08]]):

```fuga clean value=[0|1|9]
(defrecord Reihe (xs (List Int)))
(let [r (Reihe :xs (range 2))]
  (append r.xs [9]))
```

In einer Liste liegt sie, wie sie ist, auch wo die Liste mit ihrem Namen geschrieben ist ([[COLL-05]]):

```fuga finding=E-SAMMLUNG-08@1
(for-each [x (list (range 2))] (append x [1]))
```

Ein `every` gibt weiter, was sein Körper gibt:

```fuga finding=E-SAMMLUNG-08@1
(append (every 2 (range 2)) [1])
```

Einer falsch geschriebenen Form folgt er in die Teile, die der Prüfer an ihr noch ansieht ([[FIND-09]]):

```fuga finding=E-FORM-02@2,E-SAMMLUNG-08@3
(let [f (fn [xs] (append xs [1]))]
  (if true
    (f (range 2))))
```

Ein Operator, der sich selbst aufruft, gibt seine Folge weiter:

```fuga finding=E-SAMMLUNG-08@2
(defop f [(xs (List Int)) (n Int)] -> (List Int) (if (= n 0) (append xs [1]) (f xs (- n 1))))
(f (range 2) 1)
```

```fuga finding=E-SAMMLUNG-08@4
(defop f [(xs (List Int)) (n Int)] -> (List Int)
  (if (= n 0) xs (append (f xs (- n 1)) [1])))
(+ (count (f [1] 1))
   (count (f (range 2) 1)))
```
