---
type: rule
id: TIME-18
title: "Warnung bei seconds eines Int jenseits des Bereichs"
status: decided
decisions:
  - "[[ADR-0099]]"
implementation: "nicht im Modell: es kennt keine Meldungen zur Laufzeit (Kasten warnings in 20-expressions)"
---
# TIME-18 Warnung bei `seconds` eines `Int` jenseits des Bereichs

> Liegen x Sekunden eines `Int` x außerhalb des Bereichs von `Duration`, gibt `(seconds x)` eine Warnung zur Laufzeit.

Aus F1, Teil 2, Antwort (a) ([[ADR-0099]], ohne Karte), wie [[LIB-27]] für eine `Float`: `(seconds 40000000)` gibt in jedem Tick, in dem es rechnet, eine Warnung zur Laufzeit; `(seconds 36310201)` gibt keine. Das Modell kennt keine Meldungen zur Laufzeit (Kasten `warnings` in [[20-expressions]]); es zeigt den Wert nach [[TIME-17]], aber nicht die Warnung:

```fuga clean value=36310200.0
(seconds (seconds 40000000))
```
