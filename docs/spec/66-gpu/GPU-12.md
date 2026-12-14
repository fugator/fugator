---
type: rule
id: GPU-12
title: "Optimierungen ändern das Ergebnis nicht"
status: decided
source: "W7 Regel 6"
decisions:
  - "[[ADR-0058]]"
implementation: "Das Modell rechnet jeden Ausdruck, wo er steht; Hoisting, Fusion und das Verschmelzen von Passes kennt es nicht."
---
# GPU-12 Optimierungen ändern das Ergebnis nicht

> Optimierungen dürfen verschieben, was keinen Zustand trägt und das Ergebnis im zugesagten Rahmen nicht ändert (Uniform-Hoisting, Fusion, Verschmelzen von Passes).

Der Satz aus W7 Regel 6, wörtlich ([[ADR-0058]], Z1.13). `(+ h 1.0)` ergibt dasselbe, ob es je Texel oder einmal auf der CPU gerechnet wird; auf der GPU gilt der Rahmen aus [[AN-03]]:

```fuga clean value=2x1[0.375;1.125] size=2x1
(let [h 0.5]
  (generate (rel 1.0) (fn [p] (* (+ h 1.0) p.uv.x))))
```
