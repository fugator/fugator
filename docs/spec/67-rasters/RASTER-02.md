---
type: rule
id: RASTER-02
title: "Kein for-each über Pixel"
status: decided
source: "E9, Vorsatz"
decisions:
  - "[[ADR-0058]]"
implementation: "members in [[48-for-each]] kennt kein Raster; pro Texel rechnet das Lifting ([[RASTER-30]])."
---
# RASTER-02 Kein for-each über Pixel

> Es gibt kein `for-each` über Pixel.

Der Satz aus E9, wörtlich ([[ADR-0058]], Z1.16). Ein `for-each` über ein Raster hält wie jede Rechnung über etwas, das keine Sammlung ist, an den Signaturen:

```fuga clean open=raster-signatures size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (for-each [x a] (* x 2.0)))
```

Pro Texel rechnet das Lifting:

```fuga clean value=2x2[2.0;4.0|6.0;8.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (* a 2.0))
```
