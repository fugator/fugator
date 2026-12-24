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

Andere Fehler im Inneren bleiben daneben stehen, hier die Bedingung:

```fuga finding=E-TYP-09@1,E-TYP-09@3
(if 1
  2
  true)
```
