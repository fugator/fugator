---
type: rule
id: FINITE-08
title: "Endlich im Format der Zelle"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "kein eigener Code: Ein Raster rundet seine Texel, wenn es entsteht ([[RASTER-50]]), und die Zelle sieht, was dabei herauskam"
---
# FINITE-08 Endlich im Format der Zelle

> „Endlich“ heißt: im Format der Zelle darstellbar (bei 16 Bit Float bis 65504).

Satz N32 zu P5 ([[ADR-0162]]), wörtlich aus `ne-abschluss.md` 6.5 Punkt 3. Ein Raster aus `Color` hält 16 Bit ([[RASTER-50]]); erst wird gerundet, dann geprüft. Ein Bild wird zwei Ticks lang mal 30000 gerechnet und dann mal 0.5; in Tick 2 wäre es 900 000 000 und bleibt bei 30000:

```pycon
>>> text = '''(let [t (+ (prev t 0) 1)
...       f (if (< t 3) 30000.0 0.5)
...       b (* (prev b (generate (rel 1.0) (fn [p] (rgb 1.0 1.0 1.0)))) f)]
...   b)'''
>>> [bild.texels[0].channels[0] for bild, effects in run_ticks(read(text), 4, (1, 1))]
[30000.0, 30000.0, 15000.0, 7500.0]
```

65510 wird zu 65504 gerundet und ist endlich, 65520 zu Unendlich:

```pycon
>>> text = '''(let [t (+ (prev t 0) 1)
...       b (generate (rel 1.0) (fn [p] (rgb (if (= t 1) 1.0 {}) 0.0 0.0)))
...       d (prev b (generate (rel 1.0) (fn [p] (rgb 0.0 0.0 0.0))))]
...   b)'''
>>> [run_ticks(read(text.format(rot)), 2, (1, 1))[1][0].texels[0].channels[0] for rot in ('65510.0', '65520.0')]
[65504.0, 1.0]
```

Eine `Color`, die kein Texel ist, rechnet und hält 32 Bit:

```fuga clean value=70000.0,70000.0
(let [c (rgb 70000.0 0.0 0.0)
      d (prev c (rgb 0.0 0.0 0.0))]
  c.r)
```
