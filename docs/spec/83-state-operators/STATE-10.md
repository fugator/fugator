---
type: rule
id: STATE-10
title: "In `became?` steht der Fall ohne Klammern"
status: decided
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0113]]"
implementation: "`scan_became` in [[STATE-09]] schreibt jede andere Schreibweise zu den falsch geschriebenen Formen ([[FORM-01]])"
---
# STATE-10 In `became?` steht der Fall ohne Klammern

> In `became?` steht der Fall als Name ohne Klammern; anders geschrieben ist es `E-FORM-03`.

Satz N10 zu P4 ([[ADR-0113]]), wie [[LIB-57]] für `is`.

```fuga clean value=false
(defenum Farbe (Nass) (Trocken))
(became? (Nass) Trocken)
```

```fuga finding=E-FORM-03@2
(defenum Farbe (Nass) (Trocken))
(became? (Nass) (Trocken))
```

An der Stelle des Falls steht kein Ausdruck, und was dort falsch geschrieben ist, prüft der Prüfer nicht weiter; der Wert davor ist einer, und seinen Fehler meldet er dazu ([[FIND-09]]):

```fuga finding=E-FORM-03@2
(defenum Farbe (Nass) (Trocken))
(became? (Nass) (Trocken 1))
```

```fuga finding=E-FORM-03@1,E-TYP-09@1
(became? (+ 1 true))
```

```fuga finding=E-FORM-03@2
(defenum Farbe (Nass) (Trocken))
(became? (Nass))
```

```fuga finding=E-FORM-03@2
(defenum Farbe (Nass) (Trocken))
(became? (Nass) Trocken true)
```
