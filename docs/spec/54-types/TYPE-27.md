---
type: rule
id: TYPE-27
title: "Zwei Ausdrücke, die nur zueinander nicht passen"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`alike` in [[54-types]], `beside` in [[73-library]]"
---
# TYPE-27 Zwei Ausdrücke, die nur zueinander nicht passen

> Passen zwei Ausdrücke nur zueinander nicht, etwa zwei Zweige, zwei Elemente einer Liste oder die zwei Seiten von `=`, ist der spätere falsch, in einer Rechnung oder einem Vergleich aber die Sammlung, die neben einem Element steht.

Satz S4c zu P4 ([[ADR-0109]]). Der frühere sagt, was erwartet wird:

```fuga finding=E-TYP-09@2
(= 1
   true)
```

```fuga finding=E-TYP-09@3
(if true
  1
  false)
```

```fuga finding=E-TYP-09@2
(count [1
        true])
```

Auch bei Namen entscheidet ihre Folge im Vergleich, nicht die ihrer Bindungen:

```fuga finding=E-TYP-09@4
(let [b true
      a 1.5]
  (= a
     b))
```

An der Sammlung hängt der Vorschlag `for-each` ([[COLL-03]]), darum steht der Befund an ihr:

```fuga finding=E-TYP-06@1
(= [1 2]
   1)
```

```fuga finding=E-TYP-06@2
(+ 1
   [1 2])
```

Das gilt auch, wo erst ein Aufruf sagt, dass es eine Sammlung ist, und neben einem Loch:

```fuga finding=E-TYP-06@4
(let [f (fn [xs]
          (let [ys (for-each [x xs] x)]
            (<
              ys
              1.0)))]
  (f [2.0]))
```

```fuga finding=E-TYP-06@1 unfinished=1
(= (for-each [e _] 2)
   1.0)
```

```fuga finding=E-TYP-06@2 unfinished=2
(= 1.0
   (for-each [e _] 2))
```

Stehen zwei Sammlungen nebeneinander, ist es wieder die spätere:

```fuga finding=E-TYP-09@3
(let [f (fn [c]
          (= (or-else c [true])
             [1]))]
  (f (Some [false])))
```

Ebenso bei zwei Funktionen, deren Parameter nicht zueinander passen. Die `1` im Körper der ersten legt den Typ von `x` noch nicht fest ([[NUM-08]]), also ist nicht sie falsch:

```fuga finding=E-FUNKTION-04@3,E-TYP-09@4
(let [a (fn [x] (= x 1))
      b (fn [x] (not x))]
  (= a
     b))
```

Zwei Zweige sind keine Rechnung. Hier gilt der erste Teil des Satzes, und der Code folgt aus dem, was der frühere erwartet:

```fuga finding=E-TYP-07@3
(if true
  [1]
  1)
```

```fuga finding=E-TYP-06@3
(if true
  1
  [1])
```
