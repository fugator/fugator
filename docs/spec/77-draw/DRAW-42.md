---
type: rule
id: DRAW-42
title: "Probepunkte mischen"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-42 Probepunkte mischen

> Jeder Probepunkt beginnt mit dem Wert des Ziels, jede Form, die ihn deckt, mischt ihren Wert hinein, in der Reihenfolge der Instanzen und in einer Instanz der Dreiecke, und das Texel bekommt den Mittelwert seiner Probepunkte.

Satz N29, aus N22 von [[ADR-0092]] ([[ADR-0094]], Karte K9, „A: Der spätere liegt oben“, und P4). Ohne `:depth` liegt der spätere oben, auch wenn er weiter weg ist: Zuerst ein blaues Dreieck bei z = 1, dann ein rotes bei z = 0, beide über das ganze Ziel; das rote liegt weiter hinten und deckt doch alles.

```pycon
>>> zwei = '''(defrecord Ecke (pos Vec3) (color Color))
... (let [blau (rgb 0.0 0.0 1.0) rot (rgb 1.0 0.0 0.0)]
...   (draw (mesh [(Ecke :pos (vec3 -4.0 -4.0 1.0) :color blau) (Ecke :pos (vec3 8.0 -4.0 1.0) :color blau) (Ecke :pos (vec3 -4.0 8.0 1.0) :color blau)
...                (Ecke :pos (vec3 -4.0 -4.0 0.0) :color rot) (Ecke :pos (vec3 8.0 -4.0 0.0) :color rot) (Ecke :pos (vec3 -4.0 8.0 0.0) :color rot)]){}))'''
>>> picture(zwei.format(''), 2, 2, 'r'), picture(zwei.format(''), 2, 2, 'b')
('2x2[1.0;1.0|1.0;1.0]', '2x2[0.0;0.0|0.0;0.0]')
```

Ein Raster aus `Int`, `Bool`, einem Enum oder einem Vektor aus `Int` hat nur einen Probepunkt und nichts zu mitteln ([[DRAW-44]], [[DRAW-98]]). Sonst ist der Mittelwert die Summe der 16 Werte, Reihe für Reihe, mal 1/16 (P9); ein Raster aus `Color` hält ihn in 16 Bit ([[RASTER-50]], [[RASTER-52]]). Ein Grün von 0.1 auf 6 von 16 Punkten ist 0.0375 in `Float` und in 16 Bit 0.037506103515625:

```pycon
>>> picture('(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 0.0 0.1 0.0)))', 2, 2, 'g')
'2x2[0.0999755859375;0.037506103515625|0.037506103515625;0.0]'
```

## Modell

```python
def one_probe(kind):
    """A field of Int, Bool, an enum (DRAW-44) or a vector of Int (DRAW-98) has one probe, the middle of the texel."""
    return kind in ('Int', 'Bool', 'IVec2', 'IVec3') or isinstance(kind, tuple)


def paint(canvas, view, parts):
    """One shape: a triangle, or the strokes with one id (DRAW-58). Each probe that one of its parts covers mixes once,
    the value of the last part that covers it, which it computes once for the texel; with :depth only where the shape
    lies nearer (DRAW-47). The 16 probes serve the fields with many and the depth (DRAW-49), the middle the fields with one (DRAW-44)."""
    B, H = canvas.size
    wanted = [n for n in range(MIDDLE + 1) if canvas.depths is not None and n != MIDDLE or any(one_probe(kind) == (n == MIDDLE) for kind in canvas.kinds.values())]
    for row in range(H):
        for col in range(B):
            k, values, points = row * B + col, {}, probe_points(col, row, canvas.size)
            for n in wanted:
                x, y = points[n]
                e = ray(view, x, y, canvas.aspect)
                covering = [m for m, part in enumerate(parts) if part.covers(x, y, e)]
                if not covering or not nearer(canvas, k, n, [parts[m] for m in covering], e):
                    continue
                if covering[-1] not in values:
                    values[covering[-1]] = parts[covering[-1]].value(col, row)
                mix(canvas, k, n, values[covering[-1]])


def finished(canvas):
    """What draw gives: a raster, also one of records, or a record of rasters with the fields of the target in their order
    (DRAW-38, DRAW-48, DRAW-91)."""
    made = {name: raster(canvas.size, (final_texel(values, kind) for values in canvas.probes[name]))
            for name, kind in canvas.kinds.items()}
    if canvas.order is None:
        return made[None]
    if canvas.depths is not None:
        made['depth'] = Raster(canvas.size, tuple(min(d[:MIDDLE]) for d in canvas.depths))
    fields = [(name, made[name] if name in made else canvas.kept[name]) for name in canvas.order]
    if canvas.record is None:
        return Layers(tuple(fields))
    return Raster(canvas.size, tuple(Record(canvas.record, tuple((name, r.texels[k]) for name, r in fields))
                                     for k in range(len(fields[0][1].texels))))    # the raster of records it was (DRAW-22)


def final_texel(values, kind):
    """The mean of the 16 probes; of a field with one probe the value in the middle (DRAW-44)."""
    return values[MIDDLE] if one_probe(kind) else probe_mean(values[:MIDDLE])


def probe_mean(values):
    first, *rest = values
    if components(first) is not None:
        return like(first, [probe_mean(list(cs)) for cs in zip(*map(components, values))])
    s = first
    for v in rest:
        s = f_add(s, v)
    return f_mul(s, 0.0625)
```
