---
type: rule
id: RASTER-12
title: "Der Raum von 0 bis 1"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "middle in [[RASTER-11]] und sampled in [[RASTER-49]]."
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

Im Dokument ist `(vec2 0.5 0.5)` bei 1920 × 1080 der Pixel (960, 540): `(sample r (vec2 0.5 0.5) :filter :nearest)` liest dort.

Eine Lage schreibt ein Programm mit `vec2` und `vec3` aus `Float` und mit `ivec3` aus `Int`; das Modell kennt diese drei nur als Lagen, an denen `texel` und `sample` lesen. `ivec2` steht nicht im Korpus, und das Modell kennt es nicht. Was `+` und die anderen Operatoren mit Vektoren tun, sagt die Bibliothek; steht ein Vektor nicht als Lage in `texel` oder `sample`, hält der Prüfer an ihm an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(+ (vec2 0.5 0.5) 1.0)
```
