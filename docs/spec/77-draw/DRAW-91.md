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

Aus einer Zelle sieht der Prüfer das Ziel nicht ([[DRAW-92]], [[DRAW-93]]); wo der Wert dann nicht passt, hält das Modell an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x2
(let [z (prev z (generate (rel 1.0) (fn [p] 0.5)))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

Auch wo erst der Lauf sagt, ob ein `draw` im Ziel `:depth true` hat, sieht er es nicht:

```fuga clean open=raster-signatures size=2x2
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

## Modell

```python
def into_fields(fields, drawn, node):
    """The fields of the target from :into that the value of :fragment mixes into, with their kinds: each field of a
    record into the field of its name, a Color into the field color of a record of rasters, any other value into the
    raster. Where they do not fit, the checker did not see it (DRAW-92, DRAW-93), and the model stops (box
    raster-signatures)."""
    if None in drawn and None not in fields and drawn[None] == 'Color':
        drawn = {'color': 'Color'}
    if not all(name in fields and same_kind(fields[name].texels[0], kind) for name, kind in drawn.items()):
        not_modelled('raster-signatures', f'{node.items[0].text} in Zeile {node.line}: der Wert von :fragment passt nicht zum Ziel')
    return drawn


def same_kind(value, kind):
    return isinstance(kind, tuple) if isinstance(value, Case) else not isinstance(kind, tuple) and kind_of(value) == kind


def target_shown(z, facts, t, visited=()):
    """The target from :into as the text shows it: of a record of rasters its fields with their types, of a raster that
    is no record the type of its texels; None where the text does not show it. It follows a name a let binds, the
    :into of a draw, and the delegate of generate."""
    e = bound_expression(z, facts) if is_name(z) else as_read(z, facts)
    head = None if e is None or e.path in visited else built_in(e, facts)
    if head == 'generate':
        return generated(e, facts, t) if raster_type(generated(e, facts, t), t) else None
    if head not in ('draw', 'draw-strokes') or call_parts(e) is None:
        return None
    options, value = call_parts(e)[1], next((v for n, v in drawn_values(facts) if n is e), None)
    if ':into' in options:
        return target_shown(options[':into'], facts, t, visited + (e.path,))
    depth = options.get(':depth')
    if value is None or depth is not None and text_of(depth) not in ('true', 'false'):
        return None
    fields = fields_drawn(value, t)
    if depth_true(e):
        return {'depth': FLOAT} | {'color' if name is None else name: typ for name, typ in fields.items()}
    return fields if fields_in(seen(value, t), t) is not None else fields[None]
```
