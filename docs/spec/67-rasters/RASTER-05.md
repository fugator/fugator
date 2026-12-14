---
type: rule
id: RASTER-05
title: "Jeder Ausdruck bedeutet ein fertiges Raster"
status: decided
source: "E9 Regel 10"
decisions:
  - "[[ADR-0058]]"
implementation: ""over_texels in [[67-rasters]] rechnet jeden Ausdruck zu einem fertigen Raster; Passes kennt das Modell nicht.""
---
# RASTER-05 Jeder Ausdruck bedeutet ein fertiges Raster

> Jeder Ausdruck bedeutet ein fertiges Raster; Verschmelzen ist Optimierung; "Pass" ist kein Sprachbegriff.

Der Satz aus E9 Regel 10, wörtlich ([[ADR-0058]], Z1.31). Das Modell rechnet jeden Ausdruck zu einem ganzen Raster; ob die Engine `b` eigens rechnet oder mit `(* b 2.0)` verschmilzt, ändert keinen Wert, und kein Programm kann seine Passes zählen. Was die Engine daraus macht, zeigt nur `explain`:

```fuga clean value=2x2[4.0;6.0|8.0;10.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      b (+ a 1.0)]
  (* b 2.0))
```
