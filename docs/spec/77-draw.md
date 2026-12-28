---
type: chapter
title: "Zeichnen"
status: draft
date: 2026-12-20
needs:
  - "[[75-identity]]"
  - "[[76-camera]]"
---
# Zeichnen

Das Kapitel bringt aus dem Paket „Kurve, Id und Zufall“ ([[ADR-0092]]) die Kurve als Wert und `over`, und aus dem Paket „Zeichnen in 3D“ ([[ADR-0094]]) die Form der Kurve aus Bezier-Stücken, `Mesh`, `draw`, `draw-strokes` und `fit-curve`: `kern.md` 6.4 Nr. 2. Sie zeichnen in der Welt, die eine Kamera auf das Ziel abbildet ([[76-camera]]).

Eine Kurve zeigt sich als `curve` und die Liste ihrer Eckpunkte, `curve[(0.0 0.0)|(1.0 1.0)]` (T2 in [[ADR-0092]]), ein Mesh als `mesh` und die Liste seiner Eckpunkte.

```python
@dataclass(frozen=True)
class Curve:
    """A curve: its vertices in their order (DRAW-03)."""
    vertices: tuple

    def __str__(self):
        return 'curve' + str(Items(self.vertices))


@dataclass(frozen=True)
class Mesh:
    """A mesh: its vertices in their order, three for each triangle (DRAW-19)."""
    vertices: tuple

    def __str__(self):
        return 'mesh' + str(Items(self.vertices))


CURVE, MESH = 'Curve', 'Mesh'
LIBRARY_NAMES.extend([CURVE, MESH])
library_calls('curve', 'over', 'mesh', 'draw', 'draw-strokes', 'fit-curve')


def position(vertex):
    """The point of the world a vertex stands for: its pos, a Vec2 (x, y) as (x, y, 0) (CAM-02)."""
    if isinstance(vertex, Record):
        vertex = dict(vertex.fields)['pos']
    c = vertex.components
    return c if len(c) == 3 else (c[0], c[1], 0.0)
```

## Was ein Bild zeigt

Ein Raster aus `Color` schreibt das Modell wie ein Raster aus Zahlen ([[66-gpu]]), jede Farbe als ihre vier Kanäle in Klammern ([[ADR-0094]], T2). Mit `:depth true` gibt `draw` einen Record aus Rastern ohne eigenen Typ ([[DRAW-48]]); er zeigt sich mit seinen Feldern, `(:depth 2x2[…] :color 2x2[…])`. Ein Beispiel kann eine Farbe nicht in einen Block `fuga` schreiben, denn dort trennt ein Leerzeichen die Angaben; die Beispiele zeigen sie darum mit `picture` ([[76-camera]]).

```python
@dataclass(frozen=True)
class Layers:
    """A record of rasters without a type of its own (DRAW-48): its fields by name."""
    fields: tuple

    def __str__(self):
        return '(' + ' '.join(f':{f} {show_value(v)}' for f, v in self.fields) + ')'


FIELDS.append(lambda value, name, run: dict(value.fields).get(name) if isinstance(value, Layers) else None)


def layers_type(texels):
    """The type of a record of rasters: it has no name; each field with the type of its raster, from the types of the texels."""
    return Con(LAYERS, tuple(Con(name, (Con('Texture', (texel,)),)) for name, texel in texels.items()))


def layers_in(typ):
    """The fields of a record of rasters with the types of their texels; None for any other type."""
    return {field.name: field.args[0].args[0] for field in typ.args} if is_layers(typ) else None


def type_of_layer(typ, name, node, t):
    texels = layers_in(typ)
    return None if texels is None or name not in texels else Con('Texture', (texels[name],))


FIELD_TYPES.append(type_of_layer)

```

## Die Kurve

![[DRAW-01]]

![[DRAW-02]]

![[DRAW-03]]

![[DRAW-04]]

### Eckpunkte

![[DRAW-06]]

![[DRAW-07]]

![[NR-133]]

![[DRAW-97]]

![[LAYER-05]]

![[NR-195]]

### Die Form

Eine Kurve besteht aus kubischen Bezier-Stücken ([[DRAW-08]], [[DRAW-09]]); für alles, was `draw-strokes` aus ihr rechnet, zählt jedes Stück als 16 gerade Stücke ([[DRAW-15]]).

![[DRAW-08]]

![[DRAW-09]]

![[DRAW-10]]

![[DRAW-11]]

![[DRAW-12]]

![[DRAW-13]]

![[DRAW-14]]

![[DRAW-15]]

## `over`

![[DRAW-05]]

## Mesh

![[DRAW-16]]

![[DRAW-17]]

![[DRAW-18]]

![[DRAW-19]]

![[DRAW-20]]

## `draw`

`draw` und `draw-strokes` zeichnen nach demselben Ablauf: Das Ziel beginnt leer oder mit dem Inhalt von `:into` ([[DRAW-22]]); jede Form, ein Dreieck oder ein Strich, deckt Probepunkte ([[DRAW-41]], [[DRAW-53]]) und mischt ihren Wert hinein, in der Reihenfolge der Instanzen ([[DRAW-42]]); das Texel bekommt den Mittelwert seiner Probepunkte. Welche Raster ein Aufruf gibt, weiß der Prüfer aus dem Typ des Werts von `:fragment`, bei einem Record je Feld ein Raster ([[DRAW-38]]), und aus dem Ziel von `:into` ([[DRAW-22]]); daran prüft er, ob der Wert zu dem Ziel passt ([[DRAW-92]], [[DRAW-93]]) und ob Größe und Ziel zwei Achsen haben ([[DRAW-94]]). Ob ein `draw` eine Tiefe gibt, steht im Text: Hinter `:depth` steht `true` oder `false` ([[LAYER-03]]).

```python
DRAW_OPTIONS = (':instances', ':size', ':into', ':vertex', ':fragment', ':blend', ':order', ':depth', ':camera')
STROKE_OPTIONS = [':size', ':into', ':blend', ':order', ':camera', ':depth', ':curve', ':width', ':color', ':id',
                  ':grow', ':offset', ':fragment']      # a later chapter adds the slots it gives draw-strokes (79-poses)
TARGET_OPTIONS = (':size', ':into', ':blend', ':depth')
DRAWS = {'draw': TARGET_OPTIONS, 'draw-strokes': TARGET_OPTIONS}      # head of a form that draws -> those of its options that say into what and how (chapter 96 adds its own)
STROKE_READS = []         # functions(typed, element, node, typing): what a later chapter lets draw-strokes read of an element (79-poses)
PLACING = []              # functions(points, element, options, run, node): the points of a stroke in the world, after :grow and :offset (79-poses)


def draw_options(node, env, run):
    """The values of the options of a call of draw or draw-strokes, by keyword."""
    values = {word: evaluate(value, env, run) for word, value in call_parts(node)[1].items()}
    whole_kernel(node, run, *(value for word, value in values.items() if SLOTS[node.items[0].text].get(word, 'cpu') != 'cpu'))
    return values


def with_target(facts):
    """Each call of a form that draws, with those of its options that say into what and how."""
    for node in calls_of(facts, lambda head: head in DRAWS):
        if call_parts(node) is not None:
            yield node, {word: value for word, value in call_parts(node)[1].items() if word in DRAWS[node.items[0].text]}


def slot_value(options, word, args, run, node):
    """What the slot of this keyword gives for these arguments."""
    level = SLOTS[node.items[0].text].get(word, 'cpu')                       # :order lies on the CPU too
    return call(options[word], args, run if level == 'cpu' else in_gpu_body(run), node)
```

### Aufruf, Ziel und Instanzen

![[DRAW-21]]

![[DRAW-22]]

![[DRAW-91]]

![[DRAW-92]]

![[DRAW-93]]

![[DRAW-94]]

![[NR-03]]

![[NR-04]]

![[NR-06]]

![[DRAW-23]]

![[DRAW-24]]

![[DRAW-25]]

![[DRAW-26]]

![[DRAW-27]]

![[DRAW-28]]

![[DRAW-29]]

### Slots

![[DRAW-30]]

![[DRAW-31]]

![[DRAW-32]]

![[DRAW-33]]

![[DRAW-34]]

![[DRAW-35]]

![[DRAW-36]]

![[DRAW-37]]

![[DRAW-38]]

![[DRAW-84]]

![[DRAW-85]]

![[DRAW-86]]

![[DRAW-87]]

![[DRAW-88]]

![[DRAW-98]]

![[DRAW-99]]

![[NR-104]]

![[NR-105]]

![[LAYER-01]]

![[LAYER-02]]

![[LAYER-03]]

![[NR-150]]

![[LAYER-04]]

![[NR-151]]

![[NR-152]]

![[NR-01]]

![[DRAW-39]]

### Deckung und Mischen

Während `draw` oder `draw-strokes` zeichnet, hält das Modell je Feld des Ziels und je Texel die Werte seiner 16 Probepunkte und, für ein Feld aus `Int`, `Bool` oder einem Enum, den Wert in der Mitte ([[DRAW-44]]), dazu mit `:depth true` je Probepunkt die Tiefe ([[DRAW-47]]). Ein Raster aus `Color` hat ein einziges Feld ohne Namen. Eine Form ist für das Modell eine Liste von Teilen, ein Dreieck oder die Stücke eines Strichs mit gleichem `id` ([[DRAW-58]]); jedes Teil sagt, ob es einen Probepunkt deckt, wie tief es dort liegt und welchen Wert es in einem Texel hat.

```python
MIDDLE = 16               # the index of the middle of a texel among its probes, after the 16 (DRAW-40)


@dataclass
class Canvas:
    """The target while draw or draw-strokes paints: its size; for each field the value of :fragment mixes into its
    kind and per texel the values of its 16 probes and of its middle; per texel the depths of the same 17, None without
    :depth; the way to mix; the other fields of a target from :into, as they are (DRAW-91); the names of all fields of
    the target in their order, None for a raster that is no record; of a raster of records the name of the record."""
    size: tuple
    kinds: dict           # name of the field -> its kind; None names the one field of a raster that is no record
    probes: dict          # name of the field -> per texel a list of 17 values
    depths: list
    blend: str
    kept: dict            # name of a field -> its raster
    order: tuple
    record: str = None

    @property
    def aspect(self):
        return f_div(float(self.size[0]), float(self.size[1]))


@dataclass(frozen=True)
class Part:
    """A triangle, or one stroke among those with the same id: whether it covers the probe at (x, y) of the target,
    whose ray from the eye has the direction e; its depth there; its value in the texel at (col, row)."""
    covers: object        # function(x, y, e) -> bool
    depth: object         # function(e) -> the depth
    value: object         # function(col, row) -> the value
```

![[DRAW-40]]

![[DRAW-41]]

![[DRAW-42]]

![[DRAW-43]]

![[DRAW-95]]

![[DRAW-96]]

![[NR-05]]

![[DRAW-44]]

![[DRAW-45]]

![[DRAW-90]]

![[NR-02]]

![[DRAW-46]]

### Tiefe

![[DRAW-47]]

![[DRAW-48]]

![[DRAW-49]]

![[DRAW-50]]

![[DRAW-51]]

## `draw-strokes`

![[DRAW-52]]

![[DRAW-53]]

![[DRAW-54]]

![[DRAW-89]]

![[DRAW-55]]

![[DRAW-56]]

![[DRAW-57]]

![[DRAW-58]]

![[DRAW-59]]

![[DRAW-60]]

![[DRAW-61]]

![[DRAW-62]]

![[DRAW-63]]

![[DRAW-64]]

![[DRAW-65]]

![[DRAW-66]]

![[DRAW-67]]

![[DRAW-68]]

![[DRAW-69]]

![[DRAW-70]]

![[DRAW-71]]

![[DRAW-72]]

![[DRAW-82]]

![[DRAW-83]]

## Zeichnen auf der GPU

Beim Zeichnen vergleicht nicht das Programm, sondern die Engine: ob ein Probepunkt in einem Dreieck oder in einem Strich liegt. Wie weit eine Grafikkarte dabei von der Bedeutung abweichen darf, sagen diese fünf:

![[GPU-90]]

![[GPU-91]]

![[GPU-92]]

![[GPU-93]]

![[GPU-94]]

## `fit-curve`

`fit-curve` folgt dem Verfahren von Philip Schneider (Graphics Gems, 1990) ohne seine Newton-Schritte ([[ADR-0094]], Nachtrag vom 19.12.2026, 13:41 UTC).

![[DRAW-73]]

![[DRAW-74]]

![[DRAW-75]]

![[DRAW-76]]

![[DRAW-77]]

![[DRAW-78]]

![[DRAW-79]]

![[DRAW-80]]

![[DRAW-81]]
