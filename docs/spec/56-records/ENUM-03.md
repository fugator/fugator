---
type: rule
id: ENUM-03
title: "Fälle großgeschrieben"
status: decided
source: "kern 2 Nr. 4 (W10)"
decisions:
  - "[[ADR-0063]]"
implementation: "`enum_parts` in [[56-records]]; den Befund gibt [[REC-13]]"
---
# ENUM-03 Fälle großgeschrieben

> `(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`, Fälle großgeschrieben.

Z1.3 ([[ADR-0063]]). Jeder Fall steht in Klammern, mit seinem Payload oder ohne ([[ENUM-01]], [[ENUM-02]]); der Wert ist 1:

```fuga clean value=1
(defenum Modus (Ruhe) (Wild))
(match (Wild)
  ((Ruhe) 0)
  ((Wild) 1))
```

Ein Fall, der klein heißt, ist `E-NAME-04` ([[REC-13]]):

```fuga finding=E-NAME-04@1
(defenum Modus (ruhe) (Wild))
```
