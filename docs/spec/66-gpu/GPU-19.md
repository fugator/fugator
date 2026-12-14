---
type: rule
id: GPU-19
title: "Im GPU-Körper scheitert nichts"
status: decided
source: "NE 5.2b, Folge 3"
decisions:
  - "[[ADR-0058]]"
implementation: "failing_on_the_gpu in [[GPU-18]]; texel_at in [[RASTER-42]] folgt außerhalb der Randregel."
---
# GPU-19 Im GPU-Körper scheitert nichts

> In einem GPU-Körper kann nichts scheitern: `!` und `raise` sind dort ein Übersetzungsfehler, Zugriffe außerhalb folgen `:edge` (P5).

Der Satz aus NE 5.2b, wörtlich ([[ADR-0058]], Z1.63); „P5“ ist der Punkt dort. F37 steht unter [[GPU-05]]. Ein Zugriff außerhalb scheitert nicht, er folgt `:edge` ([[RASTER-42]]):

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (generate (rel 1.0) (fn [p] (sample a (vec2 -3.0 0.5)))))
```
