---
type: rule
id: NUM-04
title: "Warnung beim Umlaufen"
status: proposed
decisions:
  - "[[ADR-0017]]"
implementation: "nicht im Modell: es kennt keine Meldungen zur Laufzeit (Kasten warnings in 20-expressions)"
---
# NUM-04 Warnung beim Umlaufen

> Verlässt das genaue Ergebnis einer Grundrechenart mit `Int` den Bereich von −2147483648 bis 2147483647, ergibt das eine Warnung zur Laufzeit, außer bei einem Operator, der ausdrücklich umlaufen soll.

Hier ergibt sich −2 und dazu eine Warnung zur Laufzeit, weil das genaue Ergebnis 4294967294 ist. Das Modell kennt keine Meldungen zur Laufzeit (Kasten `warnings` in [[20-expressions]]); es zeigt den Wert nach [[NUM-03]], aber nicht die Warnung.

```fuga clean value=-2
(* 2147483647 2)
```

Die Ausnahme gilt für Operatoren, die es noch nicht gibt: Ein Hash, der mit Absicht umläuft, nähme einen eigenen Operator, der nicht warnt; welche es gibt und wie sie heißen, sagt die Bibliothek. `+`, `-`, `*` und `/` gehören nicht dazu und warnen.
