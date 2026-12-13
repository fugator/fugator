---
type: rule
id: NUM-16
title: "Warnung beim Teilen durch null"
status: proposed
decisions:
  - "[[ADR-0021]]"
implementation: "nicht im Modell: es kennt keine Meldungen zur Laufzeit (Kasten warnings in 20-expressions)"
---
# NUM-16 Warnung beim Teilen durch null

> Ist bei `/` oder `mod` mit zwei `Int` der Teiler null, ergibt das eine Warnung zur Laufzeit.

Hier ergibt sich 0 nach [[NUM-15]] und dazu eine Warnung zur Laufzeit. Das Modell kennt keine Meldungen zur Laufzeit (Kasten `warnings` in [[20-expressions]]); es zeigt den Wert, aber nicht die Warnung.

```fuga clean value=0
(mod -7 0)
```

Die Warnung gehört zu den festgelegten Ergebnissen statt eines Fehlers, die `ne-abschluss.md` 9 Nr. 3 aufzählt ("Ganzzahl-Division durch null").
