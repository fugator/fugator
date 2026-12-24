---
type: rule
id: GPU-05
title: "Die GPU-Körper"
status: decided
source: "W7 Regel 1"
decisions:
  - "[[ADR-0058]]"
implementation: "gpu_bodies mit pool_bodies in [[66-gpu]], den Delegates von `generate` in [[67-rasters]] und den GPU-Slots von `draw` und `draw-strokes` ([[DRAW-31]]); :gpu am defop hält am Kasten options ([[GPU-21]])."
---
# GPU-05 Die GPU-Körper

> GPU-Körper sind der Delegate von `generate`, Texel-Operatoren beim Lifting, die GPU-Slots von `draw`, der Körper eines `for-each` über einen GPU-Pool und der Körper eines `defop` mit der Zusage `:gpu`.

Der Satz aus W7 Regel 1, wörtlich ([[ADR-0058]], Z1.4). F37: `(div! 1.0 p.uv.x)` im Delegate von `generate` ist `E-GPU-05`, weil `div!` scheitern kann ([[GPU-18]]); im Körper eines `for-each` über einen GPU-Pool ebenso, über einen Pool mit `:domain :cpu` nicht. Das Modell hält an `div!` (Kasten `library` in [[20-expressions]]):

```pycon
>>> facts = gather(read('(generate (rel 1.0) (fn [p] (div! 1.0 p.uv.x)))'))
>>> [(f.code, f.line) for f in RULES['GPU-18'](facts)], facts.undetermined
([('E-GPU-05', 1)], ['library: Operator div! in Zeile 1'])
```

```pycon
>>> facts = gather(read('(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))]\n  (for-each [x ps] (div! 1.0 x)))'))
>>> [(f.code, f.line) for f in RULES['GPU-18'](facts)], facts.undetermined
([('E-GPU-05', 2)], ['library: Operator div! in Zeile 2'])
```

```fuga clean open=library
(let [ps (pool Float :capacity 2 :domain :cpu :init (fn [i] 1.0))]
  (for-each [x ps] (div! 1.0 x)))
```

Ein Texel-Operator beim Lifting ist ein GPU-Körper: Bekommt ein `defop` ein Raster, rechnet sein Körper je Texel ([[RASTER-31]]), und `div!` darin ist `E-GPU-05` am Aufruf ([[GPU-23]]):

```pycon
>>> facts = gather(read('(defop kehr [(x Float)] -> Float (div! 1.0 x))\n(let [a (generate (rel 1.0) (fn [p] 2.0))]\n  (kehr a))'))
>>> [(f.code, f.line) for f in RULES['GPU-18'](facts)], facts.undetermined
([('E-GPU-05', 3)], ['library: Operator div! in Zeile 1'])
```

Die Slots von `draw` kamen mit `draw` (Karte 6 „A: Später, mit den Kurven“; [[ADR-0094]]): `:vertex` und `:fragment` sind GPU-Slots ([[DRAW-31]]), und `div!` in `:fragment` ist `E-GPU-05`:

```pycon
>>> facts = gather(read('(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 -1.0 1.0) (vec2 1.0 -1.0) (vec2 1.0 1.0) (vec2 -1.0 1.0)]) :fragment (fn [f i] (rgb (div! 1.0 f.x) 0.0 0.0)))'))
>>> facts.size = (2, 2)
>>> [(f.code, f.line) for f in RULES['GPU-18'](facts)], facts.undetermined
([('E-GPU-05', 1)], ['library: Operator div! in Zeile 1'])
```

Ein Slot je Instanz auf der CPU, wie `:width` an `draw-strokes` ([[DRAW-59]]), ist kein GPU-Körper; dort meldet der Prüfer nichts:

```fuga clean open=library size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes [(Spur :curve (curve [(vec2 0.0 0.0) (vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 1.0 0.0)]) :width 0.5 :color (rgb 1.0 1.0 1.0))]
  :width (fn [s] (div! 1.0 s.width)))
```

`:gpu` am `defop` sagt [[GPU-21]].
