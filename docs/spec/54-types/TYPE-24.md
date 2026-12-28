---
type: rule
id: TYPE-24
title: "Der Code der Stelle"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`expect` und `against` in [[54-types]]"
---
# TYPE-24 Der Code der Stelle

> Passt der Typ eines Ausdrucks nicht zu dem, den seine Stelle erwartet, hat der Befund den Code dieser Stelle, auch wenn der Typ aus einem Namen oder einem Teil des Ausdrucks kommt.

Satz S3a zu P3 ([[ADR-0109]]). Eine Zelle hat den Code `E-TYP-05` ([[PREV-12]]). Die Zelle ist ein `Bool`, und das `let` gibt ein `Int`:

```fuga finding=E-TYP-05@1,W-ZUSTAND-03@1
(prev (let [x 1] x) true)
```

Mit einem Namen für das `let` ist es derselbe Fehler:

```fuga finding=E-TYP-05@2
(let [w (let [x 1] x)]
  (prev w true))
```

Vor dem letzten Ausdruck eines Körpers heißt er `E-TYP-08` ([[LET-12]]), ob die Zweige Namen oder Zahlen sind:

```fuga finding=E-TYP-08@1
(let [a true] (if a a a) 2)
```

```fuga finding=E-TYP-08@1
(let [a true] (if a 1 2) 2)
```

Eine Stelle ohne eigenen Code hat `E-TYP-06` oder `E-TYP-07`, wo eine Sammlung und ein Element sich treffen ([[COLL-03]], [[COLL-27]]), sonst `E-TYP-09`. `E-TYP-10` geht vor, denn der Befund nennt beide Zeilen ([[TYPE-22]]): `n` wird hier zuerst als `Float` gebraucht, und das `Int` der Zelle passt nur dazu nicht:

```fuga finding=E-TYP-10@1
(let [n 2 a (+ n 0.5) b (prev n 0)] b)
```

Auch wo der Prüfer die Sammlung erst aus der Stelle im `fn` kennt, ist es `E-TYP-07`; dass zwei Listen sich mischen lassen, sagt keine Instanz:

```fuga finding=E-TYP-12@1,E-TYP-07@2
(let [f (fn [r] (mix [1.0] r 1.0))]
  (f 1.0))
```

Auch wenn der Prüfer den Typ erst später erfährt, hat der Befund den Code und die Zeile der Stelle, die ihn nicht nimmt. Dass `x` ein `Int` ist, sagt hier erst der Aufruf in Zeile 4:

```fuga finding=E-TYP-09@3
(let [f (fn [xs]
          (for-each [x xs]
            (= x true)))]
  (f [1]))
```

Ebenso neben einer Zahl ohne Punkt. Dass `x` ein `Bool` ist, sagt hier erst der Aufruf in Zeile 3, und die `1` passt nicht dazu, nicht das `or-else`:

```fuga finding=E-TYP-09@2
(let [f (fn [c] (let [x (or-else c true)]
          (= x 1)))]
  (f (Some false)))
```

Der Befund steht an der Stelle, die den anderen Typ erwartet, nicht an einer, an der derselbe Wert nur weitergeht. Das Ergebnis des `fold` ist ein `Int`, und das `if` darin will einen `Bool`; das `match` nimmt ihn, wie er ist:

```fuga finding=E-TYP-09@2
(match (Some (fold 0 [1] (fn [x y]
                           (if x y y))))
  ((Some v) v)
  ((None) 1))
```

Auch neben einem zweiten Zweig, der zum ersten passt, ist es die Stelle, an die der Wert nicht kann: hier die Zelle für die Größe einer Textur, in die das `prev` eine 1 schriebe:

```fuga finding=E-TYP-05@2,E-TYP-05@3,W-ZUSTAND-03@2,W-ZUSTAND-03@3 unfinished=2,3
(if true
    (prev 1 (size-of _))
    (prev 1 (size-of _)))
```

Ein Ausdruck kann an zwei Stellen nicht passen. Ein `Int` passt nicht in die Zelle für `Float`, und deren Wert passt nicht zu `-> Int`:

```fuga finding=E-TYP-05@1,E-TYP-09@1,W-ZUSTAND-03@1
(defop f [(x Int)] -> Int (prev (+ x 1) 0.5))
(f 1)
```
