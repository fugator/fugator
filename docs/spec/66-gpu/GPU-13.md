---
type: rule
id: GPU-13
title: "Zustand wechselt nie den Ort"
status: decided
source: "W7 Regel 6"
decisions:
  - "[[ADR-0058]]"
implementation: "Die Zelle eines prev liegt, wo es steht ([[PREV-02]]); ein Delegate liest sie wie jeden Namen."
---
# GPU-13 Zustand wechselt nie den Ort

> Zustand wechselt nie durch eine Optimierung den Ort.

Der Satz aus W7 Regel 6, wörtlich ([[ADR-0058]], Z1.14). Die Zelle `z` bleibt auf der CPU, auch wenn nur ein GPU-Körper sie liest; jeder Texel hat 1.0, 2.0, 3.0. Den Ort zeigt `explain`, nicht der Wert:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[3.0;3.0] size=2x1
(let [z (+ (prev z 0.0) 1.0)]
  (generate (rel 1.0) (fn [p] z)))
```
