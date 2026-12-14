---
type: rule
id: REC-05
title: "Felder ohne Vektor"
status: decided
source: "kern 2 Nr. 3 (W10)"
decisions:
  - "[[ADR-0063]]"
implementation: "`record_parts` in [[56-records]]; den Befund gibt [[FORM-01]]"
---
# REC-05 Felder ohne Vektor

> `(defrecord Dot (id Int) (pos Vec2))`, Felder ohne Vektor.

Z1.1 ([[ADR-0063]]), wie Z11 von [[ADR-0036]] es ankündigt. Jedes Feld ist ein Name mit seinem Typ, in Klammern; der Wert ist 0.5:

```fuga clean value=0.5
(defrecord Dot (id Int) (x Float))
(let [d (Dot :id 1 :x 0.5)]
  d.x)
```

Mit einem Vektor um die Felder ist der Record anders geschrieben, als der Satz es zeigt, und der Prüfer meldet `E-FORM-03` ([[FORM-01]]):

```fuga finding=E-FORM-03@1
(defrecord Dot [(id Int) (x Float)])
```
