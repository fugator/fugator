---
type: rule
id: RASTER-12
title: "Der Raum von 0 bis 1"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "middle in [[RASTER-11]] und sampled in [[RASTER-49]]; bei `draw` middle_of und die Probepunkte in [[DRAW-40]], die Kamera in [[CAM-06]]."
---
# RASTER-12 Der Raum von 0 bis 1

> In 2D geht der Raum von `generate`, `sample` und `draw` in beiden Richtungen von 0 bis 1; `(0, 0)` ist die äußere Ecke des Texels, dessen `p.px` (0, 0) ist, und `x` und `y` wachsen mit `p.px.x` und `p.px.y`.

Satz N7 zu F5, Karte 5 „A: 0 bis 1, erste Zeile oben“ ([[ADR-0058]]). `x` wächst mit `p.px.x` und `y` mit `p.px.y`, und die Ecke (0, 0) ist die äußere Ecke des Texels mit `p.px` (0, 0). Bei 1 × 2 hat die Zeile mit `p.px.y` 0 die Mitte 0.25 in `y`:

```fuga clean value=1x2[0.25|0.75] size=1x2
(generate (rel 1.0) (fn [p] p.uv.y))
```

Liest `sample` an einer Lage dieses Raums, ist (0.25, 0.25) bei 2 × 2 die Mitte des Texels (0, 0) ([[RASTER-49]]):

```fuga clean value=gpu[1.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (sample a (vec2 0.25 0.25)))
```

Bei `draw` meint der Satz den Raum des Ziels, in dem Texel und Probepunkte liegen; die Lagen der Eckpunkte liegen in der Welt, die die Kamera auf ihn abbildet ([[CAM-10]], [[ADR-0094]]). Auf 16 × 9 geht der Raum des Ziels in beiden Richtungen von 0 bis 1, die Kamera ohne Angabe zeigt aber die Welt von x = −16/9 bis 16/9 und von y = −1 bis 1 ([[CAM-08]]). Ein Quadrat der Welt von −1 bis 1 ist darum auch im Bild ein Quadrat, 9 Texel hoch und 9 breit, in der Mitte, und deckt in jeder Zeile die Spalten 3 und 12 zur Hälfte; hier die Deckkraft in der Zeile 4:

```pycon
>>> bild = run_ticks(read('(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 -1.0 1.0) (vec2 1.0 -1.0) (vec2 1.0 1.0) (vec2 -1.0 1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))'), 1, (16, 9))[0][0]
>>> [c.channels[3] for c in bild.texels[4 * 16:5 * 16]]
[0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.5, 0.0, 0.0, 0.0]
```

Im Dokument ist `(vec2 0.5 0.5)` bei 1920 × 1080 der Pixel (960, 540): `(sample r (vec2 0.5 0.5) :filter :nearest)` liest dort.

Eine Lage schreibt ein Programm mit `vec2` und `vec3` aus `Float` und mit `ivec3` aus `Int` ([[LIB-31]]). Was `+` und die anderen Operatoren mit Vektoren tun, sagt [[LIB-33]]:

```fuga clean value=1.5
(let [v (+ (vec2 0.5 0.5) 1.0)]
  v.x)
```
