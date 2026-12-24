---
type: rule
id: GPU-64
title: "Ein GPU-Pool in einer :exact-Island bleibt ein Fehler"
status: decided
source: "W7 Regel 3"
decisions:
  - "[[ADR-0058]]"
implementation: "E-EXAKT-01 prüft das Modell nur am Zustand nativer Operatoren ([[GPU-65]]); sonst hält es an einer Island außer main an, die einen Wert auf der GPU oder readback erreicht (Kasten island-rasters in [[67-rasters]]); siehe [[GPU-32]]."
---
# GPU-64 Ein GPU-Pool in einer :exact-Island bleibt ein Fehler

> Ein GPU-Pool in einer `:exact`-Island bleibt ein Fehler; der Ausweg ist `:domain :cpu`.

Der Satz aus W7 Regel 3, wörtlich ([[ADR-0058]], Z1.10); der Code ist `E-EXAKT-01` (Zeile 7 von kern 9.2, [[GPU-32]]). Eine Island mit `:replicate :exact` und `(pool Float :capacity 8)` darin; `E-EXAKT-01` prüft das Modell nicht, es hält an der Island an (Kasten `island-rasters` in [[67-rasters]]):

```fuga open=island-rasters
(defisland sim :tick 120 :replicate :exact
  (pool Float :capacity 8))
```

Mit `:domain :cpu` ist es erlaubt:

```fuga clean
(defisland sim :tick 120 :replicate :exact
  (pool Float :capacity 8 :domain :cpu))
```
