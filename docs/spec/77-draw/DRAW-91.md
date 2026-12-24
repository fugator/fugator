---
type: rule
id: DRAW-91
title: "In ein Ziel aus :into mischen die Felder des Werts"
status: decided
decisions:
  - "[[ADR-0104]]"
---
# DRAW-91 In ein Ziel aus `:into` mischen die Felder des Werts

> Ist das Ziel aus `:into` ein Record aus Rastern, mischt `draw` jedes Feld des Werts von `:fragment` in das Feld des Ziels gleichen Namens, eine `Color` in das Feld `color`, und die übrigen Felder des Ziels bleiben, wie sie sind.

Satz S8 aus F3 ([[ADR-0104]], ohne Karte; beantwortet [[NR-03]] mit Antwort 1). [[DRAW-22]] gilt wörtlich: Das Ziel hat den Inhalt von `z` und damit seine Felder; was hineinmischt, sagen [[DRAW-37]], [[DRAW-38]] und [[DRAW-84]]. Ein zweiter Durchgang ohne Tiefentest auf ein Ziel mit Tiefe: zuerst ein blaues `dreieck` mit `:depth true`, dann `dreieck2`, die obere rechte Hälfte, weiß ohne Tiefe. Weiß mischt über Blau in das Feld `color`, und die Tiefe des ersten Durchgangs bleibt:

```pycon
>>> zwei = '''(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 0.0 0.0 1.0)))]
...   (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0)]) :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))'''
>>> picture(zwei, 2, 2)
'(:depth 2x2[8.0;8.0|8.0;1000.0] :color 2x2[(0.625 0.625 1.0 1.0);(1.0 1.0 1.0 1.0)|(0.0 0.0 0.375 0.375);(0.625 0.625 0.625 0.625)])'
```

Das Feld `color` ist genau das Raster, das ein `draw` in `z.color` gibt:

```pycon
>>> picture('''(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 0.0 0.0 1.0)))]
...   (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0)]) :into z.color :fragment (fn [f i] (rgb 1.0 1.0 1.0))))''', 2, 2, None)
'2x2[(0.625 0.625 1.0 1.0);(1.0 1.0 1.0 1.0)|(0.0 0.0 0.375 0.375);(0.625 0.625 0.625 0.625)]'
```

Ein Record mit weniger Feldern als das Ziel mischt nur in seine; das Feld `wet` bleibt, wie das erste `draw` es zeichnete, und `color` bekommt Weiß:

```fuga clean value=2x2[0.5;0.1875|0.1875;0.0] size=2x2
(defrecord Lage (color Color) (wet Float))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :fragment (fn [f i] (Lage :color (rgb 0.0 0.0 1.0) :wet 0.5)))
      y (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0)]) :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  y.wet)
```

```fuga clean value=2x2[0.8125;1.0|0.1875;0.625] size=2x2
(defrecord Lage (color Color) (wet Float))
(defrecord Nass (wet Float))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :fragment (fn [f i] (Lage :color (rgb 0.0 0.0 1.0) :wet 0.5)))
      y (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0)]) :into z :fragment (fn [f i] (Nass :wet 1.0)))]
  y.wet)
```

Ebenso ein Record, der nur `color` hat, in das Ziel eines `draw` mit `:depth true`; `depth` bleibt:

```fuga clean value=2x2[8.0;8.0|8.0;1000.0] size=2x2
(defrecord Nur (color Color))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :depth true :fragment (fn [f i] (rgb 0.0 0.0 1.0)))
      y (draw m :into z :fragment (fn [f i] (Nur :color (rgb 1.0 1.0 1.0))))]
  y.depth)
```

`draw-strokes` hat `:into` wie `draw` ([[DRAW-54]]); dort gilt dasselbe.

Ebenso, wo das Ziel aus einer Zelle kommt ([[DRAW-92]], [[DRAW-93]]):

```fuga finding=E-ZEICHNEN-08@2 size=2x2
(let [z (prev z (generate (rel 1.0) (fn [p] 0.5)))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

Wo erst der Lauf sagt, ob ein `draw` `:depth true` hat, sagt kein Text, welche Felder das Ziel hat, und das Modell hält an ([[NR-150]]):

```fuga clean open=NR-150 size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      an true
      z (draw m :depth an :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (draw m :into z :fragment (fn [f i] 1.0)))
```

Passt er, rechnet es:

```fuga clean value=2x2[1.0;0.6875|0.6875;0.5] size=2x2
(let [z (prev z (generate (rel 1.0) (fn [p] 0.5)))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into z :fragment (fn [f i] 1.0)))
```

Auch ein Raster aus Records ist ein Record aus Rastern ([[RASTER-08]]). Ein Record mit einem Teil seiner Felder mischt in diese, `b` bleibt, und das Ergebnis ist wieder ein Raster aus `Lage`, wie das Ziel ([[DRAW-22]]):

```fuga clean value=2x2[1.0;0.6875|0.6875;0.5] size=2x2
(defrecord Lage (a Float) (b Float))
(defrecord Nur (a Float))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (generate (rel 1.0) (fn [p] (Lage :a 0.5 :b p.uv.x)))
      y (draw m :into z :fragment (fn [f i] (Nur :a 1.0)))]
  y.a)
```

```fuga clean value=gpu[0.75] size=2x2
(defrecord Lage (a Float) (b Float))
(defrecord Nur (a Float))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (generate (rel 1.0) (fn [p] (Lage :a 0.5 :b p.uv.x)))
      y (draw m :into z :fragment (fn [f i] (Nur :a 1.0)))
      t (texel y (ivec2 1 1))]
  t.b)
```

```fuga clean value=2x2[1.0;0.84375|0.53125;0.75] size=2x2
(defrecord Lage (a Float) (b Float))
(defrecord Nur (a Float))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (generate (rel 1.0) (fn [p] (Lage :a 0.5 :b p.uv.x)))
      y (draw m :into z :fragment (fn [f i] (Lage :a 1.0 :b 1.0)))]
  y.b)
```

## Modell

```python
def into_fields(fields, drawn):
    """The fields of the target from :into that the value of :fragment mixes into, with their kinds: each field of a
    record into the field of its name, a Color into the field color of a record of rasters, any other value into the
    raster."""
    return {'color': 'Color'} if None in drawn and None not in fields else drawn


def target_shown(z, facts, t):
    """The target from :into: of a record of rasters its fields with their types, of a raster that is no record the type
    of its texels; None where it is no target, which has its finding (target_type)."""
    whole = final_type(z, t)
    if not shape(whole):
        return layers_in(whole)
    fields = fields_drawn(whole.args[0], t)
    return fields.get(None, fields)
```
