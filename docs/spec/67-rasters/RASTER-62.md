---
type: rule
id: RASTER-62
title: "Ein defop misst an der Island, die ihn aufruft"
status: decided
decisions:
  - "[[ADR-0104]]"
implementation: "`main_reach` in [[67-rasters]] folgt den Aufrufen von `main` in die Körper der `defop`, und [[RASTER-17]] und [[DRAW-22]] messen dort an `main`; was eine andere Island erreicht, hält am Kasten `island-rasters`."
---
# RASTER-62 Ein `defop` misst an der Island, die ihn aufruft

> Ein `(rel k)` im Körper eines `defop` und das Ziel eines `draw` oder `draw-strokes` dort ohne `:size` und `:into` messen an der Bezugsgröße der Island, in der der Aufruf des `defop` rechnet.

Satz S14 aus F6 ([[ADR-0104]], Karte 2, „A: An der Island, die ruft“; beantwortet [[NR-06]]). Ein `defop` ist ein Operator wie `draw` selbst, und eine Bezugsgröße hat eine Island, kein Text ([[RASTER-16]]). Derselbe `defop` gibt an `main` mit 4 × 1 die Breite 4, mit 2 × 1 die Breite 2; `texel` gibt sie als Wert auf der GPU ([[GPU-72]]):

```fuga clean value=gpu[4] size=4x1
(defop breite [] -> (GpuValue Int) (texel (generate (rel 1.0) (fn [p] p.size.x)) (ivec2 0 0)))
(breite)
```

```fuga clean value=gpu[2] size=2x1
(defop breite [] -> (GpuValue Int) (texel (generate (rel 1.0) (fn [p] p.size.x)) (ivec2 0 0)))
(breite)
```

Auch wo der `defop` in einem Modul ohne Island steht, wie `lib/pinsel.fuga` im Projekt des Korpus: Er zeichnet in der Größe dessen, der ihn aufruft.

```fuga clean value=1.0 size=2x2
(module haupt)
(use pinsel)
(striche (list Spur))
;; ---
(module pinsel)
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defop striche [(xs (List Spur))] -> Float (let [b (draw-strokes xs)] 1.0))
```

Ruft ihn eine andere Island als `main`, misst er an deren Bezugsgröße; die kennt das Modell nicht, und es hält an (Kasten `island-rasters` in [[67-rasters]]):

```fuga open=island-rasters
(defop breite [] -> (GpuValue Int) (texel (generate (rel 1.0) (fn [p] p.size.x)) (ivec2 0 0)))
(defisland a :tick 60 :out [(n Int :init 0)]
  (let [b (breite)] (send 1 -> n)))
```
