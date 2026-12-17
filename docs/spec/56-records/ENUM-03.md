---
type: rule
id: ENUM-03
title: "Fälle großgeschrieben"
status: decided
decisions:
  - "[[ADR-0063]]"
  - "[[ADR-0080]]"
implementation: "`enum_parts` in [[56-records]]; den Befund gibt [[REC-13]]"
---
# ENUM-03 Fälle großgeschrieben

> Ein Enum schreibt sich wie `(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`, mit großgeschriebenen Fällen.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`, Fälle großgeschrieben.“, mit der Quelle kern 2 Nr. 4 (W10). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Z1.3 ([[ADR-0063]]). Jeder Fall steht in Klammern, mit seinem Payload oder ohne ([[ENUM-01]], [[ENUM-02]]); der Wert ist 1:

```fuga clean value=1
(defenum Modus (Ruhe) (Wild))
(match (Wild)
  ((Ruhe) 0)
  ((Wild) 1))
```

Ein Teil des Payloads, dessen erstes Wort klein beginnt, nennt sein Feld, wie `(id StrokeId)` im Satz; was nach dem ersten Buchstaben kommt, zählt nicht. Der Wert ist 2.5:

```fuga clean value=2.5
(defenum Form (Punkt (xAchse Float)) (Leer))
(match (Punkt 2.5)
  ((Punkt x) x)
  ((Leer) 0.0))
```

Ein Fall ohne Klammern ist nicht so geschrieben, wie der Satz ihn zeigt, `E-FORM-03` ([[FORM-01]]), auch als erster:

```fuga finding=E-FORM-03@1
(defenum Modus Ruhe (Wild))
```

Ein Fall, der klein heißt, ist `E-NAME-04` ([[REC-13]]):

```fuga finding=E-NAME-04@1
(defenum Modus (ruhe) (Wild))
```
