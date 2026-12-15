---
type: rule
id: GPU-50
title: ":latest oder :delay k"
status: decided
source: "E10, Readback"
decisions:
  - "[[ADR-0058]]"
implementation: "eval_readback in [[GPU-53]]; ohne Echtzeit verfehlt kein readback seine Frist ([[GPU-53]]), und Warnungen zeigt das Modell nicht (Kasten warnings in [[20-expressions]])."
---
# GPU-50 :latest oder :delay k

> `:latest` (Standard) oder `:delay k` (genau k Ticks; verfehlte Fristen: voriger Wert, Fehlerstatus, Protokoll).

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.49). „Fehlerstatus“ heißt hier Warnung (NE1: „Warnung bei … E10 (verpasste Frist)“). Ohne Angabe gilt `:latest`, beim Rechnen ohne Echtzeit wie `:delay 1` (Karte 9 „A: :latest wie :delay 1“, [[GPU-57]]). `t` zählt die Ticks, und das Raster hat in jedem Texel `t`:

```fuga clean value=0.0,1.0,2.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (readback (mean (generate (rel 1.0) (fn [p] t)) :else 0.0) 0.0 :latest))
```

```fuga clean value=0.0,0.0,1.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (readback (mean (generate (rel 1.0) (fn [p] t)) :else 0.0) 0.0 :delay 2))
```

Was bei einer verfehlten Frist geschieht (voriger Wert, Warnung, Protokoll), gibt es nur in Echtzeit; das Modell rechnet ohne ([[GPU-53]]).
