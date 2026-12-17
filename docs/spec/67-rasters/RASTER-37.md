---
type: rule
id: RASTER-37
title: "Für Texturen select oder finite"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "eval_select in [[RASTER-35]]; finite kennt das Modell nicht."
---
# RASTER-37 Für Texturen select oder finite

> Für eine Wahl je Texel einer Textur gibt es `select` und `(finite x ersatz)`.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Für Texturen: `select` oder `(finite x ersatz)`.“, mit der Quelle E8. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E8, wörtlich ([[ADR-0058]], Z1.56):

```fuga clean value=2x2[0.0;0.0|3.0;4.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (select (< 2.5 a) a 0.0))
```

`finite` kommt mit NaN und Unendlich (Kasten `non-finite` in [[20-expressions]]); das Modell kennt es nicht:

```fuga clean open=library size=2x2
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (finite a 0.0))
```
