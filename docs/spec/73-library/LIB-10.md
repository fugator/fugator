---
type: rule
id: LIB-10
title: "Warnung bei Negation und Betrag am Rand"
status: decided
decisions:
  - "[[ADR-0088]]"
implementation: "nicht im Modell: es kennt keine Meldungen zur Laufzeit (Kasten warnings in 20-expressions)"
---
# LIB-10 Warnung bei Negation und Betrag am Rand

> Die Negation und der Betrag des `Int` −2147483648 ergeben eine Warnung zur Laufzeit.

Satz N10 zu P2 ([[ADR-0088]]). Das Modell kennt keine Meldungen zur Laufzeit (Kasten `warnings` in [[20-expressions]]); es zeigt den Wert nach [[LIB-09]], aber nicht die Warnung:

```fuga clean value=-2147483648
(- -2147483648)
```
