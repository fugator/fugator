---
type: rule
id: DRAW-43
title: "Mischen"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-43 Mischen

> Mischen ist `:over` (Vorgabe): z ← s + z·(1 − s.a); `:add`: z ← z + s; `:max`: je Kanal das Größere; `:replace`: z ← s; bei einem Feld aus `Float` oder einem Vektor ist `:over` wie `:replace`.

Satz N30, aus N23 von [[ADR-0092]] ([[ADR-0094]], P4). `Color` ist vormultipliziert ([[RASTER-53]]): `(rgba 1.0 1.0 1.0 0.5)` hat die Kanäle 0.5. Zweimal dasselbe Dreieck damit, im Texel oben links, das beide ganz decken: Mit `:over` ist die Deckkraft 0.5 + 0.5·0.5 = 0.75, mit `:add` 1.0, mit `:max` und `:replace` 0.5.

```pycon
>>> zweimal = '''(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0) (vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
...   :fragment (fn [f i] (rgba 1.0 1.0 1.0 0.5)) {})'''
>>> [picture(zweimal.format(art), 2, 2) for art in ('', ':blend :add', ':blend :max', ':blend :replace')]
['2x2[0.75;0.28125|0.28125;0.0]', '2x2[1.0;0.375|0.375;0.0]', '2x2[0.5;0.1875|0.1875;0.0]', '2x2[0.5;0.1875|0.1875;0.0]']
```

Bei `IVec2` und `IVec3` geht [[DRAW-98]] vor: Dort ist `:over` `E-ZEICHNEN-03`. Ein Feld aus `Float` mit `:over` nimmt den späteren Wert, 0.5 statt 0.25, wie mit `:replace`:

```pycon
>>> feld = '''(defrecord Wert (w Float))
... (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :instances [0.25 0.5] {} :fragment (fn [f i] (Wert :w i)))'''
>>> picture(feld.format(''), 2, 2) == picture(feld.format(':blend :replace'), 2, 2)
True
>>> picture(feld.format(''), 2, 2)
'2x2[(Wert :w 0.5);(Wert :w 0.1875)|(Wert :w 0.1875);(Wert :w 0.0)]'
```

Mit `:max` nimmt ein Feld aus `Float` je Probepunkt das Größere; auf dem leeren Ziel, das dort 0 hält, ist es der Wert des Dreiecks:

```fuga clean value=2x2[0.5;0.1875|0.1875;0.0] size=2x2
(defrecord Wert (farbe Color) (h Float))
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :max :fragment (fn [f i] (Wert :farbe (rgb 1.0 1.0 1.0) :h 0.5)))]
  b.h)
```

Hat ein Feld des Werts einen anderen Typ als dasselbe Feld des Ziels, hier `Vec2` statt `Float`, ist es `E-ZEICHNEN-08` ([[DRAW-92]]):

```fuga finding=E-ZEICHNEN-08@5 size=2x2
(defrecord Wert (farbe Color) (h Float))
(defrecord Anders (farbe Color) (h Vec2))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :fragment (fn [f i] (Wert :farbe (rgb 1.0 1.0 1.0) :h 0.5)))]
  (draw m :into z :fragment (fn [f i] (Anders :farbe (rgb 1.0 1.0 1.0) :h (vec2 0.5 0.5)))))
```

Eine andere Art zu mischen ist `E-ZEICHNEN-10` ([[DRAW-95]]):

```fuga finding=E-ZEICHNEN-10@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :mix :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

## Modell

```python
def mix(canvas, k, n, value):
    """The value of a shape into the probe n of the texel k of each field it mixes into that has that probe: each field
    of a record into its own, any other value into the one field (DRAW-91)."""
    fields = dict(value.fields) if isinstance(value, Record) else dict.fromkeys(canvas.kinds, value)
    for name, kind in canvas.kinds.items():
        if one_probe(kind) == (n == MIDDLE):
            canvas.probes[name][k][n] = blended(canvas.blend, kind, canvas.probes[name][k][n], fields[name])


def blended(blend, kind, z, s):
    """z, the value of the probe so far, with the value s of a shape mixed in: of a Color or a vector per channel."""
    if blend == ':replace' or blend == ':over' and kind != 'Color':
        return s
    zs, ss = components(z) or (z,), components(s) or (s,)
    if blend == ':over':
        out = [f_add(c, f_mul(d, f_sub(1.0, s.channels[3]))) for c, d in zip(ss, zs)]
    elif blend == ':add':
        out = [f_add(d, c) for c, d in zip(ss, zs)]
    else:                                                  # :max; no other comes so far (DRAW-96)
        out = [SCALAR['max'](c, d) for c, d in zip(ss, zs)]
    return like(z, out) if components(z) is not None else out[0]
```
