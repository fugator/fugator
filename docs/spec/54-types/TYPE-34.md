---
type: rule
id: TYPE-34
title: "Ein Loch neben einem bekannten Typ"
status: decided
decisions:
  - "[[ADR-0125]]"
diagnostic: E-TYP-09
implementation: "`completed`, `together` und `beside_a_hole` in [[54-types]]"
---
# TYPE-34 Ein Loch neben einem bekannten Typ

> Müssen zwei Stellen denselben Typ haben und steht an der einen ein Loch, wird dort der Typ der anderen erwartet, am Startwert eines `prev` der Typ dessen, was es schreibt.

Aus dem Bau des Pakets Löcher und Fehler ([[ADR-0125]]). Dass beide Zweige eines `if` denselben Typ haben, sagt [[IF-01]], dass in eine Zelle nur kommt, was den Typ ihres Startwerts hat, [[PREV-12]]. Ohne diesen Satz wüsste niemand, welchen Typ das `if` hier hat, und ein falscher Gebrauch fiele erst im Lauf auf:

```fuga finding=E-TYP-09@1 unfinished=1
(size-of (if true 1 _))
```

```fuga finding=E-TYP-09@1,W-ZUSTAND-03@1 unfinished=1
(size-of (prev 1 _))
```

Den Typ zeigt die Liste der unfertigen Stellen ([[HOLE-02]]); für jede der vier Formen steht ein Beispiel in [[90-program]].

Das gilt auch für ein Loch in einer Liste oder in einem Fall. Hier ist `x` eine Liste von `Int`, und die Summe mit einem Text ist ein Fehler:

```fuga finding=E-TYP-09@2 unfinished=1
(let [x (if true [_] [1])]
  (+ "a" (at! x 0)))
```

Auch die Elemente einer Liste haben einen Typ ([[COLL-05]]), ebenso die Schlüssel und die Werte einer Map ([[DATA-09]]). Ein Loch, das vor den anderen steht, ändert daran nichts: Der Fehler steht weiter an dem Element, das nicht zu denen vor ihm passt.

```fuga finding=E-TYP-09@2 unfinished=1
[_ "a"
 1]
```

```fuga finding=E-TYP-09@2 unfinished=1
(let [xs [(Some _) (Some "a")]
      n (+ 1 (or-else (at! xs 0) 2))]
  n)
```

```fuga finding=E-TYP-09@2 unfinished=1
(let [m {1 _ 2 0.5}]
  (+ "a" (or-else (get m 1) "b")))
```

```fuga finding=E-TYP-09@3 unfinished=1,2
(let [m {_ 1
         "a" _
         2 1}]
  m)
```

Ebenso bei einem eigenen Operator, dessen Parameter dieselbe Typvariable haben ([[TYPE-08]]); das Loch darf vor dem anderen Argument stehen:

```fuga finding=E-TYP-09@2 unfinished=2
(defop erstes [(a t) (b t)] -> t a)
(+ 1 (erstes _ "a"))
```

Eine Funktion ist auch neben einem Loch kein Element ([[FN-27]]); der Fehler steht an ihr und nicht am Loch:

```fuga finding=E-FUNKTION-02@2 unfinished=1
[_
 (fn [x] 1)]
```

```fuga finding=E-FUNKTION-02@2 unfinished=1
{1 _
 2 (fn [x] 1)}
```

Sagt auch die andere Stelle nichts, bleibt der Typ offen, und das ist kein Fehler ([[TYPE-07]]):

```fuga clean value=_ unfinished=1,1
(if true _ _)
```

```fuga clean value=1 unfinished=1
(let [x (if true [] _)] 1)
```

```fuga clean value=1 unfinished=1
(let [x (if true [[]] [_])] 1)
```

Offen lässt das Loch nur, was an seiner Stelle steht. Hier sind die Löcher Schlüssel, und dass kein Typ für die Elemente der Listen feststeht, ist wie ohne sie ein Fehler ([[TYPE-13]]):

```fuga finding=E-TYP-01@1 unfinished=1,1
(let [m (if true {_ []} {_ []})] 1)
```

Ein Zahlliteral neben dem Loch bekommt seinen Typ weiter vom Gebrauch ([[TYPE-04]]):

```fuga clean value=2.5 unfinished=1
(+ (if true 2 _) 0.5)
```

```fuga value=_,1.5,1.5 finding=W-ZUSTAND-03@1 unfinished=1
(+ (prev 1 _) 0.5)
```

Sagt ihn nur das Loch, ist es ein `Int` wie überall:

```fuga finding=E-TYP-09@1 unfinished=1
(+ 3000000000 _)
```

Was nicht zum Rest eines Startwerts passt, in dem ein Loch steht, ist falsch, wo das `prev` es schreibt ([[PREV-12]]):

```fuga finding=E-TYP-05@3 unfinished=4
(let [x "a"]
  (prev
    x
    [_]))
```

Auch neben einem Loch kommt in eine Zelle keine Funktion ([[FN-29]]):

```fuga finding=E-FUNKTION-02@1,W-ZUSTAND-03@1 unfinished=1
(prev (fn [x] 1) _)
```

Ebenso, wo das `prev` nur den Namen seiner eigenen Zelle schreibt und jemand ihn aufruft. Das ist je Zelle ein Fehler, und kein zweiter folgt ihm, auch nicht im zweiten Zweig ([[ZS-23]]):

```fuga finding=E-FUNKTION-02@2,E-FUNKTION-02@3 unfinished=2,3
(if true
    (let [x (prev x _)] (x x))
    (let [x (prev x _)] (x x)))
```

Schreibt es eine Zahl, die erst später im `let` steht, hält die Zelle einen `Int`. Falsch ist dann nur der Aufruf, wie mit `0` an der Stelle des Lochs:

```fuga finding=E-TYP-09@3 unfinished=1
(let [x (prev y _)
      y 1]
  (x 1))
```
