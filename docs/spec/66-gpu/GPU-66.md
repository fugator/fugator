---
type: rule
id: GPU-66
title: "Was in :exact laufen darf, soweit es die GPU betrifft"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "E-EXAKT-01 prüft das Modell nicht; es hält an einer Island außer main an, die einen Wert auf der GPU oder readback erreicht (Kasten island-rasters in [[67-rasters]]); siehe [[GPU-65]]."
---
# GPU-66 Was in :exact laufen darf, soweit es die GPU betrifft

> Zeile „darf in `:exact` laufen“ von 9.4, soweit sie die GPU betrifft: „kein GPU-Zustand, kein GPU-Pool, kein `readback`“, je Ausprägung, „geprüft an der Island“; und „in einer `:exact`-Island gilt 9.2 durch Operatoren hindurch“.

Die Zeile aus der Tabelle von kern 9.4, als Satz gefasst wie Z1.61 im Dokument, mit ihren Worten in Anführungszeichen ([[ADR-0058]]). Beispiele stehen unter [[GPU-65]]; Zustand im Delegate ist schon außerhalb einer Island ein Fehler ([[RASTER-14]]), ein `prev` über ein Raster dort `E-EXAKT-01`, und das Modell hält an der Island an (Kasten `island-rasters` in [[67-rasters]]):

```fuga open=island-rasters size=2x1
(defisland sim :tick 120 :replicate :exact
  (let [b (prev b (generate (rel 1.0) (fn [p] 0.0)))]
    b))
```
