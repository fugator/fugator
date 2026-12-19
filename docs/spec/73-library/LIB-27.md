---
type: rule
id: LIB-27
title: "Warnung beim Umwandeln"
status: decided
decisions:
  - "[[ADR-0088]]"
implementation: "nicht im Modell: es kennt keine Meldungen zur Laufzeit (Kasten warnings in 20-expressions)"
---
# LIB-27 Warnung beim Umwandeln

> Wird eine `Float` zum `Int` oder zur `Duration` und liegt sie außerhalb ihres Bereichs oder ist sie NaN, gibt es eine Warnung zur Laufzeit.

Satz N27 zu P9 ([[ADR-0088]]). Das Modell kennt keine Meldungen zur Laufzeit (Kasten `warnings` in [[20-expressions]]); es zeigt den Wert nach [[LIB-25]], aber nicht die Warnung:

```fuga clean value=2147483647
(int 30000000000.0)
```
