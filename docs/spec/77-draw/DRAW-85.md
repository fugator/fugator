---
type: rule
id: DRAW-85
title: "Ein solches Raster mischt wie ein Feld"
status: decided
decisions:
  - "[[ADR-0104]]"
diagnostic: E-ZEICHNEN-03
implementation: "`fields_drawn` in [[DRAW-38]] gibt dem Raster ein Feld ohne Namen mit dem Typ des Werts; [[DRAW-43]] und [[DRAW-44]] mischen es wie jedes Feld."
---
# DRAW-85 Ein solches Raster mischt wie ein Feld

> Ein solches Raster mischt wie ein Feld seines Typs.

Satz S2 aus F1 Teil 1 ([[ADR-0104]], ohne Karte; beantwortet [[NR-01]]). Was [[DRAW-43]] und [[DRAW-44]] von einem Feld sagen, gilt für ein Raster nach [[DRAW-84]]. Ein `Int` hat einen Probepunkt und mischt nur mit `:replace`; mit `:over`, der Vorgabe, ist es `E-ZEICHNEN-03`:

```fuga finding=E-ZEICHNEN-03@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] 7))
```

```fuga clean value=2x2[7;0|0;0] size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] 7))
```

Ebenso ein `Bool`:

```fuga finding=E-ZEICHNEN-03@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :max :fragment (fn [f i] true))
```

Eine `Float` mit `:over` ist wie mit `:replace`: Von zwei Instanzen nimmt jeder Probepunkt den späteren Wert, 0.5 statt 0.25. Mit `:add` addieren sie sich zu 0.75:

```fuga clean value=2x2[0.5;0.1875|0.1875;0.0] size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :instances [0.25 0.5] :fragment (fn [f i] i))
```

```fuga clean value=2x2[0.75;0.28125|0.28125;0.0] size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :instances [0.25 0.5] :blend :add :fragment (fn [f i] i))
```
