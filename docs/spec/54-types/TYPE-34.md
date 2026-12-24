---
type: rule
id: TYPE-34
title: "Ein Loch neben einem bekannten Typ"
status: decided
decisions:
  - "[[ADR-0125]]"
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

Sagt auch die andere Stelle nichts, bleibt der Typ offen, und das ist kein Fehler ([[TYPE-07]]):

```fuga clean value=_ unfinished=1,1
(if true _ _)
```

```fuga clean value=1 unfinished=1
(let [x (if true [] _)] 1)
```

Ein Zahlliteral neben dem Loch bekommt seinen Typ weiter vom Gebrauch ([[TYPE-04]]):

```fuga clean value=2.5 unfinished=1
(+ (if true 2 _) 0.5)
```

```fuga value=_,1.5,1.5 finding=W-ZUSTAND-03@1 unfinished=1
(+ (prev 1 _) 0.5)
```

Was nicht zum Rest eines Startwerts passt, in dem ein Loch steht, ist falsch, wo das `prev` es schreibt ([[PREV-12]]):

```fuga finding=E-TYP-05@3 unfinished=4
(let [x "a"]
  (prev
    x
    [_ 1]))
```

Auch neben einem Loch kommt in eine Zelle keine Funktion ([[FN-29]]):

```fuga finding=E-FUNKTION-02@1,W-ZUSTAND-03@1 unfinished=1
(prev (fn [x] 1) _)
```
