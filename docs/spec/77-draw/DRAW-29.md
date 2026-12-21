---
type: rule
id: DRAW-29
title: "Ohne Instanzen ist i (nothing)"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`instance_type` und `instances_of` in [[DRAW-26]]."
---
# DRAW-29 Ohne Instanzen ist i (nothing)

> Ohne `:instances` ist `i` `(nothing)`.

Satz N20b, aus N13 von [[ADR-0092]] ([[ADR-0094]], P2; E12: „Ohne Instanzen bleiben die Delegates zweistellig“). `i` hat dann den Typ `Unit`, und mit ihm rechnen ist ein Fehler:

```fuga finding=E-TYP-09@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb (+ i 1.0) 0.0 0.0)))
```

```fuga clean size=2x2
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 0.0 0.0)))]
  (size-of b))
```
