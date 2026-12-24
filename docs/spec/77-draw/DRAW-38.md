---
type: rule
id: DRAW-38
title: "Ein Record aus Rastern"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-38 Ein Record aus Rastern

> Gibt `:fragment` einen Record, ist das Ziel ein Record aus Rastern, eines je Feld.

Satz N26b, aus N19 von [[ADR-0092]] ([[ADR-0094]], P4). Ein Record mit einer Farbe und einer Nummer: zwei Raster, `farbe` wie in [[DRAW-37]], `nr` 7 in jedem Texel, dessen Mitte das Dreieck deckt ([[DRAW-44]]). Es zeigt sich Texel für Texel, wie jedes Raster aus Records ([[DRAW-100]]):

```pycon
>>> picture('''(defrecord Lage (farbe Color) (nr Int))
... (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace
...   :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :nr 7)))''', 2, 2)
'2x2[(Lage :farbe (1.0 1.0 1.0 1.0) :nr 7);(Lage :farbe (0.375 0.375 0.375 0.375) :nr 0)|(Lage :farbe (0.375 0.375 0.375 0.375) :nr 0);(Lage :farbe (0.0 0.0 0.0 0.0) :nr 0)]'
```

Seine Felder sind Rasterfelder: aus `Color`, einer Zahl, einem Vektor, `Bool` oder einem Enum ohne Payload ([[DRAW-86]]). Gibt `:fragment` keinen Record, sondern eine Zahl, ist das Ziel ein Raster aus Zahlen ([[DRAW-84]]):

```fuga clean value=2x2[1.0;0.375|0.375;0.0] size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] 1.0))
```

## Modell

Der Prüfer merkt sich zu jedem `draw` und `draw-strokes` den Typ des Werts von `:fragment` ([[DRAW-89]]); für den Lauf gibt er daraus die Felder eines neuen Ziels mit ihrer Art (`TYPED` in [[20-expressions]]): je Feld seinen Typ, bei einem Enum seinen ersten Fall ([[DRAW-24]]), und dazu den Namen des Records ([[DRAW-100]]).

```python
TARGET = 'target'         # under (TARGET, the written place of a call) the run finds the fields of a new target and the name of the record that :fragment gives, None where it gives none


def fields_drawn(value, t):
    """The fields of the target that the value of :fragment gives, with their types: of a record its fields, of any
    other value the one field without a name (DRAW-37, DRAW-84)."""
    whole = seen(value, t)
    fields = fields_in(whole, t)
    return {None: whole} if fields is None else {name: seen(typ, t) for name, typ in fields.items()}


def kind_of_type(typ, t):
    """The kind of a field of the target: the name of its type, of an enum ('enum', its first case); None for a type
    no raster of draw holds."""
    if is_enum(typ, t):
        return ('enum', next(iter(defined_in(t.facts).enums[typ.name][1])))
    return typ.name if typ in (FLOAT, VEC2, VEC3, COLOR, INT, IVEC2, IVEC3, BOOL) else None


@functools.lru_cache(maxsize=32)
def targets(trees):
    """For the run: the fields of a new target of each draw and draw-strokes, by the written place of the call."""
    t = typing(gather(trees))
    return {(TARGET, node.path): ({name: kind_of_type(typ, t) for name, typ in fields_drawn(value, t).items()},
                                  None if fields_in(seen(value, t), t) is None else seen(value, t).name)
            for node, value in drawn_values(t.facts)}


TYPED.append(targets)
```
