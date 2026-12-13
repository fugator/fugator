---
type: rule
id: TYPE-04
title: "Zweige mit dem Ausdruck"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell prüft keine Typen (Kasten `signatures` in [[20-expressions]]) und kennt kein `match`"
---
# TYPE-04 Zweige mit dem Ausdruck

> Die Zweige eines `if` oder `match` bekommen ihren Typ mit dem Ausdruck: `(if c 1 0.5)` ist ein `Float`.

Eine Folge von F1 B, bestätigt als Z13 ([[ADR-0036]]); [[IF-01]] verlangt zwei Zweige gleichen Typs. In `(if true 1 0.5)` ist die `1` deshalb ein `Float`, und der Wert ist 1.0. Das Modell kennt keine Typen; es sieht aber, dass die Zweige verschiedene Arten haben, und hält an ([[IF-01]]). Ebenso, wo das `if` in einer Rechnung mit einem `Float` steht; verlangt ist 1.5:

```fuga clean open=signatures
(+ (if true 1 0.5) 0.5)
```

Sind beide Zweige Zahlliterale ohne Punkt und erwartet niemand einen `Float`, ist das `if` ein `Int`:

```fuga clean value=1
(if true 1 2)
```

Bei `match` ebenso: Hier ist die `1` ein `Float`, und der Wert ist 1.0. Das Modell kennt weder Enums noch `match`:

```fuga clean open=library
(defenum Modus (Ruhe) (Wild))
(match (Ruhe)
  ((Ruhe) 1)
  ((Wild) 0.5))
```
