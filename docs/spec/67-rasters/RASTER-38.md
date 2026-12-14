---
type: rule
id: RASTER-38
title: "Die Bedingung liegt auf der Ebene der Form"
status: decided
source: "E8"
decisions:
  - "[[ADR-0058]]"
implementation: ""lifted_condition in [[GPU-30]].""
---
# RASTER-38 Die Bedingung liegt auf der Ebene der Form

> Die Bedingung einer Form liegt auf der Ebene, auf der die Form steht.

Der Satz aus E8, wörtlich ([[ADR-0058]], Z1.53). Im Delegate von `generate` liegt die Bedingung eines `if` beim Texel:

```fuga clean value=2x1[1.0;0.0] size=2x1
(generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) 1.0 0.0)))
```

Dasselbe `if` über `a` selbst steht auf oberster Ebene und ist `E-LIFT-01`:

```fuga finding=E-LIFT-01@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (if (< 0.5 a) 1.0 0.0))
```
