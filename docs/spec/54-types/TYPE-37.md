---
type: rule
id: TYPE-37
title: "Das falsche Ergebnis eines fn"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`misplaced` und `against` in [[54-types]]"
---
# TYPE-37 Das falsche Ergebnis eines `fn`

> Gibt ein `fn` einen anderen Typ, als die Stelle erwartet, an der er steht, ist der letzte Ausdruck seines Körpers falsch, mit dem Code, den er am Ende eines `defop` bekäme.

Satz K14 ([[ADR-0150]]), zu Issue #434 (Punkt 27) und #465 (Punkt 4). [[TYPE-28]] sagt es für `let` und `do`: Falsch ist der letzte Ausdruck, nicht die ganze Form. Hier ist es der Körper eines `fn`; `[x]` ist eine Liste, wo eine Zahl hingehört ([[COLL-03]]), wie im `defop` darunter:

```fuga finding=E-TYP-06@3
(defop doppelt [(g (Fn [Int] Int))] -> Int (g (g 1)))
(doppelt (fn [x]
  [x]))
```

```fuga finding=E-TYP-06@2
(defop h [(x Int)] -> Int
  [x])
(h 1)
```

Auch wo nicht der ganze Typ falsch ist, sondern nur, was in ihm steht:

```fuga finding=E-TYP-09@3
(defop d [(g (Fn [Int] (List Bool)))] -> Int 1)
(d (fn [x]
  [x]))
```

```fuga finding=E-TYP-09@3
(defop d [(g (Fn [Int] (Option Bool)))] -> Int 1)
(d (fn [x]
  (Some x)))
```

```fuga finding=E-TYP-09@3
(fold [true] [1 2]
  (fn [a x]
    [x]))
```

Auch über ein `let` im Körper, in einem `fn`, den ein `fn` gibt, und an einem Operator der Bibliothek:

```fuga finding=E-TYP-09@4
(defop doppelt [(g (Fn [Int] Int))] -> Int (g (g 1)))
(doppelt (fn [x]
  (let [y (+ x 1)]
    (< y 2))))
```

```fuga finding=E-TYP-06@4
(defop innen [(g (Fn [Int] (Fn [Int] Int)))] -> Int 1)
(innen (fn [x]
  (fn [y]
    [y])))
```

```fuga finding=E-TYP-06@2
(fold 0 [1 2] (fn [a b]
  [a]))
```

Auch wo erst der Aufruf von `h` den `fn` an die Stelle bringt, die eine Liste will:

```fuga finding=E-TYP-07@4
(defop l [(g (Fn [Int] (List Int)))] -> Int 1)
(let [h (fn [k] (l k))]
  (h (fn [x]
    (+ x 1))))
```

Ein Name am Ende des Körpers ist die Stelle, wenn er dort nicht passt; sein Typ kommt von woanders:

```fuga finding=E-TYP-09@4
(defop o [(g (Fn [] Int))] -> Int 1)
(let [m true]
  (o (fn []
    m)))
```

Passen schon die Parameter nicht, ist der ganze `fn` falsch, und es bleibt bei einem Befund. Ein zu kurzer:

```fuga finding=E-TYP-09@2
(defop zwei [(g (Fn [Int Int] Int))] -> Int 1)
(zwei (fn [x]
  [x]))
```

Einer, der ein Paar zerlegt, wo eine Zahl kommt:

```fuga finding=E-TYP-09@2
(defop g [(f (Fn [Int] Int))] -> Int 1)
(g (fn [[a b]]
  [1]))
```

Zeigt sich der Typ eines Parameters erst an seinem Gebrauch, meldet der Prüfer das Ergebnis; ist es richtig, den Gebrauch:

```fuga finding=E-TYP-06@3
(defop g [(f (Fn [Bool] Int))] -> Int 1)
(g (fn [x]
  [(int x)]))
```

```fuga finding=E-TYP-09@3
(defop g [(f (Fn [Bool] Int))] -> Int 1)
(g (fn [x]
  (int x)))
```

Steht an der Stelle nicht der `fn`, sondern sein Name, ist der Name falsch ([[TYPE-26]]):

```fuga finding=E-TYP-09@4
(defop doppelt [(g (Fn [Int] Int))] -> Int (g (g 1)))
(let [liste (fn [x]
  [x])]
  (doppelt liste))
```
