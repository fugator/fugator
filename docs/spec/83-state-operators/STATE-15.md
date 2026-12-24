---
type: rule
id: STATE-15
title: "Doppelte Schlüssel"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "noch keine: Meldungen zur Laufzeit zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]])"
---
# STATE-15 Doppelte Schlüssel

> Doppelte Schlüssel in `added` und `removed` geben eine Warnung zur Laufzeit.

Satz N15 zu W1 ([[ADR-0113]]), wie [[EACH-27]] und [[FADE-47]]. Das Programm läuft weiter:

```fuga clean value=[],[]
(added [1 1] :key (fn [x] x))
```

Die Warnung zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]]).
