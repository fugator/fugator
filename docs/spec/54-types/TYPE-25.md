---
type: rule
id: TYPE-25
title: "Zweige, die nicht zueinander passen"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`type_if` in [[54-types]], ebenso die Typen von `match` ([[58-match]]) und `xfade` ([[63-transitions]])"
---
# TYPE-25 Zweige, die nicht zueinander passen

> Passen die Zweige eines Ausdrucks nicht zueinander, meldet der Prüfer nur das und nicht auch, dass der ganze Ausdruck nicht an seine Stelle passt.

Satz S3b zu P3 ([[ADR-0109]]). Vor dem letzten Ausdruck müsste das `if` `Unit` sein ([[LET-12]]). Solange die Zweige verschieden sind, kommt `E-TYP-08` nicht dazu, gleich welcher von ihnen `Unit` ist:

```fuga finding=E-TYP-09@2
(let [a 1]
  (if true (nothing) 2)
  a)
```

```fuga finding=E-TYP-09@2
(let [a 1]
  (if true true 2)
  a)
```

Bei `match` und `xfade` ebenso, gleich ob der erste Zweig einen Typ festlegt oder ein Zahlliteral ohne Punkt ist:

```fuga finding=E-TYP-09@4
(defenum E (A) (B))
(not (match (A)
       ((A) 1.5)
       ((B) true)))
```

```fuga finding=E-TYP-09@4
(defenum E (A) (B))
(not (match (A)
       ((A) 1)
       ((B) true)))
```

```fuga finding=E-TYP-09@4
(defenum E (A) (B))
(not (xfade (A) :time 1.0
       ((A) 1.0)
       ((B) true)))
```

Passen die Zweige zueinander, zählt der Typ des Ganzen, und der Befund steht am `match` ([[TYPE-28]]):

```fuga finding=E-TYP-09@3
(defenum E (A) (B))
(not
  (match (A)
    ((A) 1)
    ((B) 2)))
```

`(+ a 1)` gibt hier nie eine Funktion ([[LIB-33]]), auch wenn der Typ von `a` erst am Aufruf steht. Der `fn` im anderen Zweig passt also nicht dazu, und dass das `if` eine Funktion gäbe ([[FN-29]]), kommt nicht dazu:

```fuga finding=E-TYP-09@4
(let [f (fn [a]
          (if true
            (+ a 1)
            (fn [c] 1)))]
  (f 1))
```

Was in einem Zweig selbst falsch ist, bleibt daneben stehen. `max` gibt nie eine Funktion, und ein `Bool` hat kein `<` ([[LIB-14]]):

```fuga finding=E-TYP-12@3,E-TYP-09@4
(let [f (fn [a b]
          (if true
            (max a b)
            (fn [c] 1)))]
  (f true false))
```

Ebenso ein Literal, das für ein `Int` zu groß ist ([[NUM-12]]):

```fuga finding=E-TYP-09@3,E-TYP-09@4
(let [f (fn [a]
          (if true
            (+ a 3000000000)
            (fn [c] 1)))]
  1)
```

Welchen Typ `y` hat, sagt der Aufruf hier nicht; ein Zweig, der zur Summe passt, sagte es. Was die leere Liste enthält, ist also kein zweiter Fehler ([[TYPE-20]]):

```fuga finding=E-TYP-09@4
(let [f (fn [y]
          (if true
            (+ y y)
            (fn [a] 1)))]
  (count [(f (at! [] 0))]))
```

Andere Fehler im Inneren bleiben daneben stehen, hier die Bedingung:

```fuga finding=E-TYP-09@1,E-TYP-09@3
(if 1
  2
  true)
```
