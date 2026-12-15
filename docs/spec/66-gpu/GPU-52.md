---
type: rule
id: GPU-52
title: "readback in einer :exact-Island"
status: decided
source: "E10, Readback"
decisions:
  - "[[ADR-0058]]"
implementation: "E-EXAKT-01 prüft das Modell nicht; es hält an einer Island außer main an, die einen Wert auf der GPU oder readback erreicht (Kasten island-rasters in [[67-rasters]]); siehe [[GPU-65]]."
---
# GPU-52 readback in einer :exact-Island

> In einer `:exact`-Island ein Fehler.

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.51); der Code ist `E-EXAKT-01` (Zeile 7 von kern 9.2, [[GPU-32]]). Probe F65: ein `readback` in einer Island mit `:replicate :exact`. `E-EXAKT-01` prüft das Modell nicht; es hält an der Island an (Kasten `island-rasters` in [[67-rasters]]):

```fuga open=island-rasters
(defisland sim :tick 120 :replicate :exact
  (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0))
```
