---
type: rule
id: RASTER-15
title: "Jede Island hat eine Bezugsgröße"
status: decided
source: "E9 Regel 12"
decisions:
  - "[[ADR-0058]]"
implementation: "Run.size in [[20-expressions]]: die Bezugsgröße von main, wo der Lauf eine nennt ([[ADR-0062]]); ohne sie [[RASTER-17]]."
---
# RASTER-15 Jede Island hat eine Bezugsgröße

> Jede Island hat eine Bezugsgröße für `(rel k)` (Standard: erster Ausgang, sonst `:size`).

Der Satz aus E9 Regel 12, wörtlich ([[ADR-0058]], Z1.35). Das „sonst“ der Klammer kann heißen „wenn es keinen Ausgang gibt“ oder „wenn `:size` dasteht“ (P4 im Dokument des Pakets). Karte 7 hat die zweite Lesart gewählt: Steht `:size` da, geht es vor ([[RASTER-16]]).

Das Modell kennt die Bezugsgröße einer Island außer `main` nicht (Kasten `island-rasters` in [[67-rasters]]) und Ausgänge nicht (Kasten `outputs` in [[62-effects]]). Die Bezugsgröße von `main` nennt deshalb das Beispiel selbst, mit dem Attribut `size=` am Block ([[ADR-0062]]): Es ist die Größe des Geräts, an das `main` mit `output` schreibt. `(rel k)` rechnet mit ihr ([[RASTER-18]]):

```fuga clean value=2x1 size=4x2
(rel 0.5)
```
