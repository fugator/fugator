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

Satz N26b, aus N19 von [[ADR-0092]] ([[ADR-0094]], P4). Ein Record mit einer Farbe und einer Nummer: zwei Raster, `farbe` wie in [[DRAW-37]], `nr` 7 in jedem Texel, dessen Mitte das Dreieck deckt ([[DRAW-44]]):

```pycon
>>> picture('''(defrecord Lage (farbe Color) (nr Int))
... (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace
...   :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :nr 7)))''', 2, 2)
'(:farbe 2x2[(1.0 1.0 1.0 1.0);(0.375 0.375 0.375 0.375)|(0.375 0.375 0.375 0.375);(0.0 0.0 0.0 0.0)] :nr 2x2[7;0|0;0])'
```

Seine Felder sind Rasterfelder: aus `Float`, `Vec2`, `Vec3`, `Color`, `Int`, `Bool` oder einem Enum. Was `draw` zeichnet, wenn `:fragment` etwas anderes gibt, etwa eine Zahl, einen Record mit einer Liste oder mit `:depth true` einen Record mit einem Feld `depth`, sagt kein Satz ([[NR-01]]):

```fuga clean open=NR-01 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] 1.0))
```

## Modell

Der Prüfer merkt sich zu jedem `draw` den Typ des Werts von `:fragment`; für den Lauf gibt er daraus die Felder eines neuen Ziels mit ihrer Art (`TYPED` in [[20-expressions]]): je Feld seinen Typ, bei einem Enum seinen ersten Fall ([[DRAW-24]]).

```python
TARGET = 'target'         # under (TARGET, the written place of a call) the run finds the fields of a new target


def fields_drawn(value, t):
    """The fields of the value of :fragment with their types: of a record its fields, of a Color the one field without
    a name; {} for any other."""
    whole = seen(value, t)
    if whole == COLOR:
        return {None: COLOR}
    if is_record(whole, t):
        return {name: seen(typ, t) for name, typ in t.facts.notes['fields'][whole.name].items()}
    return {}


def kind_of_type(typ, t):
    """The kind of a field of the target: the name of its type, of an enum ('enum', its first case); None for a type
    no raster of draw holds."""
    if is_enum(typ, t):
        return ('enum', next(iter(defined_in(t.facts).enums[typ.name][1])))
    return typ.name if typ in (FLOAT, VEC2, VEC3, COLOR, INT, BOOL) else None


@rule('DRAW-38')
def what_is_drawn(facts):
    """A value of :fragment that is neither a Color nor a record of such fields, or with :depth a record with a field
    depth (NR-01); for draw-strokes only a Color."""
    t = typing(facts)
    for node, value in facts.notes.get('drawn', []) + facts.notes.get('stroked', []):
        whole, fields = seen(value, t), fields_drawn(value, t)
        depth = call_parts(node)[1].get(':depth')
        if whole != ANY and not isinstance(whole, Var) and (
                not fields or any(kind_of_type(typ, t) is None for typ in fields.values())
                or depth is not None and text_of(depth) != 'false' and 'depth' in fields
                or node.items[0].text == 'draw-strokes' and fields != {None: COLOR}):
            leave_open(facts, 'NR-01', f'was {node.items[0].text} in Zeile {node.line} zeichnet, wenn :fragment {show_type(whole)} gibt')
    yield from ()


def mentions(node, names):
    return node.text in names if isinstance(node, Atom) else any(mentions(item, names) for item in node.items)


@functools.lru_cache(maxsize=32)
def targets(trees):
    """For the run: the fields of a new target of each draw and draw-strokes, by the written place of the call."""
    if not any(mentions(tree, ('draw', 'draw-strokes')) for tree in trees):
        return {}
    t = typing(gather(trees))
    return {(TARGET, node.path): {name: kind_of_type(typ, t) for name, typ in fields_drawn(value, t).items()}
            for node, value in t.facts.notes.get('drawn', []) + t.facts.notes.get('stroked', [])}


TYPED.append(targets)
```
