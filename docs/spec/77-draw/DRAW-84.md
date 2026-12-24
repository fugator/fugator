---
type: rule
id: DRAW-84
title: "Ein Raster aus dem Typ des Werts"
status: decided
decisions:
  - "[[ADR-0104]]"
---
# DRAW-84 Ein Raster aus dem Typ des Werts

> Gibt `:fragment` eine Zahl, einen Vektor, ein `Bool` oder ein Enum ohne Payload, ist das Ziel ein Raster dieses Typs.

Satz S1 aus F1 Teil 1 ([[ADR-0104]], ohne Karte; beantwortet [[NR-01]] mit Antwort 1). Neben [[DRAW-37]] und [[DRAW-38]] liest der Satz `:fragment`, wie `generate` seinen Delegate liest ([[RASTER-09]]): Das Raster hat den Typ dessen, was je Texel herauskommt. Hier `dreieck`, das Dreieck, das die obere linke Hälfte deckt; auf 2 × 2 Texeln deckt es das Texel oben links ganz, die beiden auf der Diagonale zu 6 von 16 Probepunkten und das unten rechts nicht:

```fuga clean value=2x2[1.0;0.375|0.375;0.0] size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] 1.0))
```

Ein Vektor mischt je Komponente:

```pycon
>>> picture('(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (vec2 1.0 0.5)))', 2, 2)
'2x2[(1.0 0.5);(0.375 0.1875)|(0.375 0.1875);(0.0 0.0)]'
```

Ein `Int`, ein `Bool` und ein Fall eines Enums haben einen Probepunkt in der Mitte des Texels und mischen nur mit `:replace` ([[DRAW-44]]); die Mitten der beiden Texel auf der Diagonale liegen auf ihrer rechten Kante und gehören nicht dazu ([[DRAW-41]]). Wo nichts deckt, bleibt das leere Ziel: 0, `false`, der erste Fall ([[DRAW-24]]):

```fuga clean value=2x2[7;0|0;0] size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] 7))
```

```fuga clean value=2x2[true;false|false;false] size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] true))
```

```pycon
>>> picture('''(defenum Ampel (Rot) (Gelb) (Gruen))
... (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Gelb)))''', 2, 2)
'2x2[(Gelb);(Rot)|(Rot);(Rot)]'
```

Ein Raster aus Zahlen liest das Modell wie jedes, hier mit `texel`:

```fuga clean value=gpu[1.0] size=2x2
(let [r (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] 1.0))]
  (texel r (ivec2 0 0)))
```

Ein Raster aus `IVec2` oder `IVec3`, Vektoren aus `Int`, hat einen Probepunkt wie eines aus `Int` ([[DRAW-98]]); ein Wert, der kein Record ist und keiner der Typen des Satzes und keine `Color`, etwa ein Fall eines Enums mit Payload, ist `E-ZEICHNEN-08` ([[DRAW-99]]).

## Modell

```python
def raster_type(typ, t):
    """Is this a type whose rasters draw makes: Color (DRAW-37), a number, a vector, Bool or an enum without payload?"""
    if is_enum(typ, t):
        return not any(defined_in(t.facts).enums[typ.name][1].values())
    return typ in (COLOR, FLOAT, INT, VEC2, VEC3, IVEC2, IVEC3, BOOL)


def known_type(typ):
    """A type the checker knows: no open variable, and not the type that fits every type."""
    return isinstance(typ, Con) and typ.name != '?'


def depth_true(node):
    """Does the text say :depth true at this call?"""
    depth = call_parts(node)[1].get(':depth')
    return depth is not None and text_of(depth) == 'true'
```
