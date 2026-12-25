---
type: rule
id: REC-05
title: "Felder ohne Vektor"
status: decided
decisions:
  - "[[ADR-0063]]"
  - "[[ADR-0080]]"
implementation: "`record_parts` in [[56-records]]; den Befund gibt [[FORM-01]]"
---
# REC-05 Felder ohne Vektor

> Ein Record schreibt sich wie `(defrecord Dot (id Int) (pos Vec2))`, mit Feldern ohne Vektor.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`(defrecord Dot (id Int) (pos Vec2))`, Felder ohne Vektor.“, mit der Quelle kern 2 Nr. 3 (W10). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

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

Was in einem Record oder einem Enum steht, ist auch dann ein Feld, wenn es aussieht wie eine Definition; `farbe` ist hier ein `defop` und kein Typ ([[TYPE-09]]):

```fuga finding=E-TYP-03@1
(defrecord Lampe (defop farbe))
(defop farbe [] -> Int 1)
(farbe)
```

```fuga finding=E-TYP-03@1
(defenum Licht (Blau (defop farbe)))
(defop farbe [] -> Int 1)
(farbe)
```
