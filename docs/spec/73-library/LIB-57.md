---
type: rule
id: LIB-57
title: "In `is` steht der Fall ohne Klammern"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-57 In `is` steht der Fall ohne Klammern

> In `is` steht der Fall als Name ohne Klammern; anders geschrieben ist es `E-FORM-03`.

Satz N57, die Antwort A auf Karte 4 ([[ADR-0088]]); wie die anderen Umschreibungen ([[FORM-01]]).

```fuga finding=E-FORM-03@2
(defenum Wetter (Trocken) (Nass))
(is (Trocken) (Trocken))
```

```fuga finding=E-FORM-03@2
(defenum Modus (Zeige Int) (Aus))
(is (Zeige 3) (Zeige 0))
```

## Modell

```python
# what LIB-57 says, scan_is does: anything but (is x F) with a name F is E-FORM-03 (FORM-01)
```
