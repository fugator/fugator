---
type: rule
id: TYPE-21
title: "Je Code und Zeile ein Befund"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`report` in [[54-types]]"
---
# TYPE-21 Je Code und Zeile ein Befund

> Je Code und Zeile gibt es höchstens einen Befund der Typen, auch wo in einer Zeile zwei Fehler gleicher Art stehen.

Satz S2b zu P2 ([[ADR-0109]]); so stand es als Lesart in [[ADR-0063]]. Befunde der Typen sind die Codes `E-TYP-…`, `E-AUFRUF-…`, `E-FUNKTION-…`, `E-MUSTER-02`, `E-MUSTER-03`, `E-SAMMLUNG-07`, `E-SPEICHER-01` und `E-ZEICHNEN-01`. Nach der ersten Reparatur kommt der zweite:

```fuga finding=E-TYP-09@1
(= (not 1) (not 2))
```

In zwei Zeilen sind es zwei:

```fuga finding=E-TYP-09@1,E-TYP-09@2
(= (not 1)
   (not 2))
```

Zwei Codes in einer Zeile ebenso:

```fuga finding=E-TYP-06@1,E-TYP-09@1
(= (+ 1 [1]) (not 2))
```
