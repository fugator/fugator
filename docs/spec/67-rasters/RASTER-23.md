---
type: rule
id: RASTER-23
title: "Was erst zur Laufzeit feststeht, prüft die Laufzeit"
status: decided
source: "E9 Regel 5"
decisions:
  - "[[ADR-0058]]"
implementation: ""common_size in [[RASTER-24]].""
---
# RASTER-23 Was erst zur Laufzeit feststeht, prüft die Laufzeit

> Wo das erst zur Laufzeit feststeht, prüft die Laufzeit (Fehlerstatus).

Der Satz aus E9 Regel 5, wörtlich ([[ADR-0058]], Z1.24). „Fehlerstatus“ heißt hier Fehler (NE1: „Fehler bei E9 Regel 5 (Größen)“), und was er bedeutet, sagt [[RASTER-24]]. Hier zeigt der Text an `(rel k)` keine Zahl, und erst beim Rechnen sind die Größen 1 × 1 und 2 × 1:

```fuga clean open=failure size=4x2
(let [k 0.25]
  (+ (generate (rel k) (fn [p] 1.0)) (generate (rel 0.5) (fn [p] 1.0))))
```
