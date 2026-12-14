---
type: rule
id: GPU-45
title: "Schleifen nach Ebene"
status: decided
source: "E10, Schleifen"
decisions:
  - "[[ADR-0058]]"
implementation: "Das Modell rechnet eine Schleife im Delegate je Texel und eine über Raster auf oberster Ebene über ganze Raster ([[RASTER-30]])."
---
# GPU-45 Schleifen nach Ebene

> Schleifen nach Ebene: `iterate`, `iterate-until`, `fold` werden im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes.

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.45). Im Delegate eine Schleife je Texel, auf oberster Ebene eine Folge von Passes über das ganze Raster:

```fuga clean value=2x1[0.03125;0.09375] size=2x1
(generate (rel 1.0) (fn [p] (iterate p.uv.x 3 (fn [x i] (* x 0.5)))))
```

```fuga clean value=2x2[0.25;0.5|0.75;1.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (iterate a 2 (fn [t i] (* t 0.5))))
```
