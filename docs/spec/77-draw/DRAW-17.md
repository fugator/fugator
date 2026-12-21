---
type: rule
id: DRAW-17
title: "Eckpunkte eines Mesh"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`vertex_named` in [[DRAW-06]] gilt für Kurve und Mesh."
---
# DRAW-17 Eckpunkte eines Mesh

> Der Eckpunkt eines Mesh ist `Vec2`, `Vec3` oder ein Record mit dem Feld `pos` von einem dieser Typen.

Satz N11, aus N2 von [[ADR-0092]] ([[ADR-0094]], P14). Ein Mesh aus `Vec2` liegt wie eine Kurve aus `Vec2` in der Ebene z = 0 ([[CAM-02]]). Ein Record mit `pos` und einem Feld, das `:fragment` liest ([[DRAW-35]]):

```fuga clean value=1
(defrecord Ecke (pos Vec2) (hell Float))
(let [g (mesh [(Ecke :pos (vec2 0.0 0.0) :hell 0.0) (Ecke :pos (vec2 1.0 0.0) :hell 1.0) (Ecke :pos (vec2 0.0 1.0) :hell 0.0)])] 1)
```
