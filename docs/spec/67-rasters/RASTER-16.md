---
type: rule
id: RASTER-16
title: "Die Bezugsgröße kommt aus :size, sonst vom ersten Ausgang"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "Run.size in [[20-expressions]]; eine Island mit :size hält am Kasten library (defisland kennt das Modell nicht, Kasten island-syntax in [[60-islands]]), output am Kasten outputs."
---
# RASTER-16 Die Bezugsgröße kommt aus :size, sonst vom ersten Ausgang

> Die Bezugsgröße einer Island ist ihr `:size`; ohne `:size` die Größe des ersten Ausgangs, an den sie mit `output` ein Raster schreibt.

Satz N13 zu P4, Karte 7 „A: :size vor dem ersten Ausgang“ ([[ADR-0058]]). „Erster“ heißt erster im Text. `main` mit `(output main bild)` auf einem Bildschirm mit 1920 × 1080 hat die Bezugsgröße 1920 × 1080; im Modell nennt sie das Attribut `size=` ([[RASTER-15]]):

```fuga clean value=1920x1080 size=1920x1080
(rel 1.0)
```

Den Ausgang selbst und eine Island mit `:size` kennt das Modell nicht: Am Ausgang hält es am Kasten `outputs` ([[62-effects]]), an `defisland` am Kasten `library` wie an jedem Namen, den es nicht kennt ([[20-expressions]]):

```fuga clean open=outputs size=2x1
(output main (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean open=library
(defisland bild :size [640 360] (generate (rel 1.0) (fn [p] 1.0)))
```
