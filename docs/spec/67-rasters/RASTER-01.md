---
type: rule
id: RASTER-01
title: "Eine Textur ist keine Sammlung"
status: decided
source: "E9, Vorsatz"
decisions:
  - "[[ADR-0058]]"
implementation: "members in [[48-for-each]] kennt kein Raster; was ein Aggregat über ein Raster rechnet, sagt [[RASTER-54]]."
---
# RASTER-01 Eine Textur ist keine Sammlung

> Eine Textur ist ein Wert auf einem Raster, keine Sammlung.

Der Satz aus E9, wörtlich ([[ADR-0058]], Z1.15). In den Beispielen dieses Kapitels ist `a` das Raster `[1.0 2.0 | 3.0 4.0]` aus dem Dokument des Pakets, bei der Bezugsgröße 2 × 2 so gerechnet: `(+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))` ([[RASTER-11]]). Über ein Raster läuft keine Rechnung, die eine Sammlung braucht. Das Dokument sagt dazu „passt nicht“; welcher Fehler das ist, sagen die Typen, und das Modell hält an wie bei `(for-each [x 5] x)`:

```fuga clean open=raster-signatures size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (fold 0.0 a (fn [s x] (+ s x))))
```

Ein Aggregat nimmt ein Raster dagegen ([[RASTER-54]]), und sein Ergebnis ist ein Wert auf der GPU ([[RASTER-33]]):

```fuga clean value=gpu[10.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (sum a))
```
