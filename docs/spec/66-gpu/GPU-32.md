---
type: rule
id: GPU-32
title: "GPU-Zustand, GPU-Pool oder readback in einer :exact-Island"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "E-EXAKT-01 prüft das Modell nur am Zustand nativer Operatoren ([[GPU-65]]); sonst hält es an einer Island außer main an, die einen Wert auf der GPU oder readback erreicht (Kasten island-rasters in [[67-rasters]]); siehe [[GPU-64]]."
---
# GPU-32 GPU-Zustand, GPU-Pool oder readback in einer :exact-Island

> GPU-Zustand, ein GPU-Pool oder ein `readback` in einer `:exact`-Island ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „GPU-Zustand, GPU-Pool oder `readback` in einer `:exact`-Island“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 7 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-EXAKT-01`; der Ausweg ist `:visual` oder `:domain :cpu` (F07, F45, F64 bis F66). F07: `(prev fb (fill (rel 1.0) (rgb 0 0 0)))` in einer Island mit `:replicate :exact`. `E-EXAKT-01` prüft das Modell nicht; es hält an der Island an (Kasten `island-rasters` in [[67-rasters]]):

```fuga open=island-rasters
(defisland sim :tick 60 :replicate :exact
  (prev fb (generate (rel 1.0) (fn [p] 0.0))))
```
