---
type: rule
id: TYPE-04
title: "Zweige mit dem Ausdruck"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0036]]"
  - "[[ADR-0111]]"
  - "[[ADR-0112]]"
  - "[[ADR-0113]]"
  - "[[ADR-0123]]"
---
# TYPE-04 Zweige mit dem Ausdruck

> Die Zweige eines `if` oder `match` bekommen ihren Typ mit dem Ausdruck: `(if c 1 0.5)` ist ein `Float`.

Eine Folge von F1 B, bestätigt als Z13 ([[ADR-0036]]); [[IF-01]] verlangt zwei Zweige gleichen Typs. In `(if true 1 0.5)` ist die `1` deshalb ein `Float`, und der Wert ist 1.0. Ebenso, wo das `if` in einer Rechnung mit einem `Float` steht; der Wert ist 1.5:

```fuga clean value=1.5
(+ (if true 1 0.5) 0.5)
```

Sind beide Zweige Zahlliterale ohne Punkt und erwartet niemand einen `Float`, ist das `if` ein `Int`:

```fuga clean value=1
(if true 1 2)
```

Bei `match` ebenso: Hier ist die `1` ein `Float`, und der Wert ist 1.0:

```fuga clean value=1.0
(defenum Modus (Ruhe) (Wild))
(match (Ruhe)
  ((Ruhe) 1)
  ((Wild) 0.5))
```

Passen die Zweige nicht zusammen, hat der Wert eines Zweigs nicht den Typ, der an seiner Stelle erwartet wird; das ist `E-TYP-09`, und diese Regel gibt den Code für jeden solchen Wert, wo keine andere einen nennt:

```fuga finding=E-TYP-09@1
(if true 1 false)
```

## Modell

Den Befund findet der Prüfer der Typen ([[54-types]]); die Regel gibt ihn.

```python
@rule('TYPE-04')
def type_not_expected(facts):
    """A value whose type is not the one expected at its place."""
    return typed_findings(facts, 'E-TYP-09')
```
