---
type: rule
id: GPU-52
title: "readback in einer :exact-Island"
status: decided
source: "E10, Readback"
decisions:
  - "[[ADR-0058]]"
implementation: "Islands außer main kennt das Modell nicht (Kasten island-syntax in [[60-islands]]); siehe [[GPU-65]]."
---
# GPU-52 readback in einer :exact-Island

> In einer `:exact`-Island ein Fehler.

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.51); der Code ist `E-EXAKT-01` (Zeile 7 von kern 9.2, [[GPU-32]]). Probe F65: ein `readback` in einer Island mit `:replicate :exact`. Eine Island mit Angaben kennt das Modell nicht; es hält an `defisland`:

```fuga open=library
(defisland sim :replicate :exact
  (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0))
```
