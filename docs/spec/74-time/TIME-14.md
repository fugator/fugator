---
type: rule
id: TIME-14
title: "Warnung bei `cycle` ohne Periode"
status: decided
decisions:
  - "[[ADR-0088]]"
implementation: "nicht im Modell: es kennt keine Meldungen zur Laufzeit (Kasten warnings in 20-expressions)"
---
# TIME-14 Warnung bei `cycle` ohne Periode

> Ist `d` nicht größer als null, ergibt `(cycle t d)` eine Warnung zur Laufzeit.

Satz N71 zu P23 ([[ADR-0088]]), wie [[NUM-16]]. Das Modell kennt keine Meldungen zur Laufzeit (Kasten `warnings` in [[20-expressions]]); es zeigt den Wert nach [[TIME-13]], aber nicht die Warnung:

```fuga clean value=0.0
(cycle now (seconds 0.0))
```
