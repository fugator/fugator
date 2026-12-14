---
type: rule
id: GPU-32
title: "GPU-Zustand, GPU-Pool oder readback in einer :exact-Island"
status: decided
source: "kern 9.2"
decisions:
  - "[[ADR-0058]]"
implementation: "Islands außer main kennt das Modell nicht (Kasten island-syntax in [[60-islands]]); siehe [[GPU-64]]."
---
# GPU-32 GPU-Zustand, GPU-Pool oder readback in einer :exact-Island

> GPU-Zustand, GPU-Pool oder `readback` in einer `:exact`-Island

Zeile 7 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-EXAKT-01`; der Ausweg ist `:visual` oder `:domain :cpu` (F07, F45, F64 bis F66). F07: `(prev fb (fill (rel 1.0) (rgb 0 0 0)))` in einer Island mit `:replicate :exact`. Eine Island mit Angaben kennt das Modell nicht; es hält an `defisland`:

```fuga clean open=library
(defisland sim :replicate :exact
  (prev fb (generate (rel 1.0) (fn [p] 0.0))))
```
