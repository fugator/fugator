---
type: rule
id: RASTER-16
title: "Die Bezugsgröße kommt aus :size, sonst vom ersten Ausgang"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "Run.size in [[20-expressions]], für die Ticks von main; :size am Kopf einer Island hält am Kasten island-rasters in [[67-rasters]], output am Kasten outputs."
---
# RASTER-16 Die Bezugsgröße kommt aus :size, sonst vom ersten Ausgang

> Die Bezugsgröße einer Island ist ihr `:size`; ohne `:size` die Größe des ersten Ausgangs, an den sie mit `output` ein Raster schreibt.

Satz N13 zu P4, Karte 7 „A: :size vor dem ersten Ausgang“ ([[ADR-0058]]). „Erster“ heißt erster im Text. `main` mit `(output main bild)` auf einem Bildschirm mit 1920 × 1080 hat die Bezugsgröße 1920 × 1080; im Modell nennt sie das Attribut `size=` ([[RASTER-15]]):

```fuga clean value=1920x1080 size=1920x1080
(rel 1.0)
```

Den Ausgang selbst und die Bezugsgröße einer Island außer `main` kennt das Modell nicht: Am Ausgang hält es am Kasten `outputs` ([[62-effects]]), an `:size` am Kopf einer Island am Kasten `island-rasters` ([[67-rasters]]). Eine feste Größe schreibt sich dort `(pixels 640 360)` ([[RASTER-65]]); als Liste `[640 360]`, wie das Beispiel hier vor [[ADR-0104]] schrieb, ist sie `E-TYP-09` ([[RASTER-67]]):

```fuga clean open=outputs size=2x1
(output main (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean open=island-rasters
(defisland bild :tick 60 :size (pixels 640 360) (generate (rel 1.0) (fn [p] 1.0)))
```

```pycon
>>> facts = gather(read('(defisland bild :tick 60 :size [640 360] (generate (rel 1.0) (fn [p] 1.0)))'))
>>> [(f.code, f.line) for f in RULES['RASTER-67'](facts)]
[('E-TYP-09', 1)]
```
