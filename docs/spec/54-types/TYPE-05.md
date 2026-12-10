---
type: rule
id: TYPE-05
title: "Wo ein Typ erwartet wird"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell prüft keine Typen (Kasten `signatures` in [[20-expressions]]) und kennt weder Records noch Enums oder Interfaces; an einem `defop` hält es an, wo ein Wert nicht zum Typ seiner Signatur passt"
---
# TYPE-05 Wo ein Typ erwartet wird

> Ein Typ wird unter anderem erwartet am Parameter eines `defop` und einer Methode, am Ergebnis eines `defop`, an einem Feld im Konstruktor, am Payload eines Falls und an der anderen Zahl einer Rechnung (Satz 7).

Bestätigt als Z7 ([[ADR-0036]]). "Satz 7" ist der von [[ADR-0017]], als Regel [[NUM-07]]. Die Liste ist nicht abgeschlossen; wie weit ein erwarteter Typ wirkt, sagen [[TYPE-01]] und [[TYPE-02]]. An jeder dieser Stellen ist ein Zahlliteral ohne Punkt ein `Float`, wo ein `Float` erwartet wird ([[NUM-08]]). Das Modell kennt keine dieser Stellen außer der Rechnung und hält an.

Am Parameter eines `defop`: Die `1` ist 1.0, das Ergebnis 2.0.

```fuga clean open=signatures
(defop doppelt [(x Float)] -> Float
  (* x 2.0))
(doppelt 1)
```

Am Ergebnis eines `defop`: Der Körper `1` ist 1.0.

```fuga clean open=signatures
(defop eins [(x Float)] -> Float
  1)
(eins 0.5)
```

Am Parameter einer Methode: `w` ist in `lerp` ein `Float`, die `1` also 1.0, und das Ergebnis ist 1.0.

```fuga clean open=library
(lerp 0.0 1.0 1)
```

An einem Feld im Konstruktor und am Payload eines Falls ist die `1` ebenso ein `Float`:

```fuga clean open=library
(defrecord Punkt (x Float))
(Punkt :x 1)
```

```fuga clean open=library
(defenum Form (Kreis (r Float)) (Leer))
(Kreis 1)
```

An der anderen Zahl einer Rechnung: In `(+ 1 0.5)` ist die `1` ein `Float`, und das Ergebnis ist 1.5. Das Modell hält an, wo sich ein `Int` und ein `Float` begegnen:

```fuga clean open=signatures
(+ 1 0.5)
```
