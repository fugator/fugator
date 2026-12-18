---
type: rule
id: TIME-08
title: "Warnung beim Umlaufen der Zeit"
status: decided
decisions:
  - "[[ADR-0088]]"
implementation: "nicht im Modell: es kennt keine Meldungen zur Laufzeit (Kasten warnings in 20-expressions)"
---
# TIME-08 Warnung beim Umlaufen der Zeit

> Verlässt eine Rechnung mit Zeiten den Bereich ihres Typs, ergibt das eine Warnung zur Laufzeit.

Satz N65 zu P21 ([[ADR-0088]]). Das Modell kennt keine Meldungen zur Laufzeit (Kasten `warnings` in [[20-expressions]]); es zeigt den Wert nach [[TIME-07]], aber nicht die Warnung:

```fuga clean value=true
(< (+ (seconds 20000000.0) (seconds 20000000.0)) (seconds 0.0))
```
