---
type: rule
id: REC-10
title: "Ein Feld an with, das es nicht gibt"
status: decided
decisions:
  - "[[ADR-0063]]"
implementation: "`type_with` in [[56-records]]; den Befund gibt [[REC-07]]"
---
# REC-10 Ein Feld an with, das es nicht gibt

> Ein Feld, das der Record nicht hat, und ein Feld zweimal sind an `with` `E-TYP-04`.

N9 zu P4 ([[ADR-0063]]), wie im Konstruktor ([[REC-01]]). `Dot` hat kein Feld `farbe`:

```fuga finding=E-TYP-04@3
(defrecord Dot (id Int) (x Float))
(let [d (Dot :id 1 :x 0.5)]
  (with d :farbe 2))
```

`x` steht zweimal:

```fuga finding=E-TYP-04@3
(defrecord Dot (id Int) (x Float))
(let [d (Dot :id 1 :x 0.5)]
  (with d :x 1.0 :x 2.0))
```
