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

Ein Feld aus `Float` mit `:over` nimmt den späteren Wert, 0.5 statt 0.25, wie mit `:replace`:

```pycon
>>> feld = '''(defrecord Wert (w Float))
... (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :instances [0.25 0.5] {} :fragment (fn [f i] (Wert :w i)))'''
>>> picture(feld.format(''), 2, 2) == picture(feld.format(':blend :replace'), 2, 2)
True
>>> picture(feld.format(''), 2, 2)
'(:w 2x2[0.5;0.1875|0.1875;0.0])'
```

Mit `:max` nimmt ein Feld aus `Float` je Probepunkt das Größere; auf dem leeren Ziel, das dort 0 hält, ist es der Wert des Dreiecks:

```fuga clean value=2x2[0.5;0.1875|0.1875;0.0] size=2x2
(defrecord Wert (farbe Color) (h Float))
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :max :fragment (fn [f i] (Wert :farbe (rgb 1.0 1.0 1.0) :h 0.5)))]
  b.h)
```

Hat ein Feld des Werts eine andere Art als dasselbe Feld des Ziels, hier `Vec2` statt `Float`, sagt kein Satz, wie es sich mischt; dort hält das Modell an ([[NR-03]]):

```fuga clean open=NR-03 size=2x2
(defrecord Wert (farbe Color) (h Float))
(defrecord Anders (farbe Color) (h Vec2))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :fragment (fn [f i] (Wert :farbe (rgb 1.0 1.0 1.0) :h 0.5)))]
  (draw m :into z :fragment (fn [f i] (Anders :farbe (rgb 1.0 1.0 1.0) :h (vec2 0.5 0.5)))))
```

Eine andere Art zu mischen kennt kein Satz; dort hält das Modell an ([[NR-05]]):

```fuga clean open=NR-05 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :mix :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

## Modell

```python
def mix(canvas, k, n, value):
    """The value of a shape into the probe n of the texel k of each field that has that probe; a value whose fields
    are not those of the target the model does not mix (NR-03)."""
    fields = dict(value.fields) if isinstance(value, Record) else {None: value}
    if set(fields) != set(canvas.kinds) or not all(same_kind(fields[name], kind) for name, kind in canvas.kinds.items()):
        open_question('NR-03', f'{show_value(value)} passt nicht zu den Feldern des Ziels')
    for name, kind in canvas.kinds.items():
        if one_probe(kind) == (n == MIDDLE):
            canvas.probes[name][k][n] = blended(canvas.blend, kind, canvas.probes[name][k][n], fields[name])


def same_kind(value, kind):
    return isinstance(kind, tuple) if isinstance(value, Case) else not isinstance(kind, tuple) and kind_of(value) == kind


def blended(blend, kind, z, s):
    """z, the value of the probe so far, with the value s of a shape mixed in: of a Color or a vector per channel."""
    if blend == ':replace' or blend == ':over' and kind != 'Color':
        return s
    zs, ss = components(z) or (z,), components(s) or (s,)
    if blend == ':over':
        out = [f_add(c, f_mul(d, f_sub(1.0, s.channels[3]))) for c, d in zip(ss, zs)]
    elif blend == ':add':
        out = [f_add(d, c) for c, d in zip(ss, zs)]
    elif blend == ':max':
        out = [max(c, d) for c, d in zip(ss, zs)]
    else:
        open_question('NR-05', f'die Art zu mischen {blend}')
    return like(z, out) if components(z) is not None else out[0]
```
