---
type: rule
id: DRAW-22
title: "Das Ziel"
status: decided
diagnostic: E-GROESSE-02
decisions:
  - "[[ADR-0094]]"
---
# DRAW-22 Das Ziel

> Das Ziel von `draw` ist ein neues Raster der Größe `:size` oder, mit `:into z`, ein neues Raster mit dem Inhalt von `z`; ohne beide ist die Größe `(rel 1.0)`.

Satz N15, aus N9 von [[ADR-0092]] ([[ADR-0094]], P7). Ohne `:size` und `:into` hat das Ziel die Bezugsgröße der Island ([[RASTER-16]]), im Beispiel die Größe, die `picture` nennt:

```pycon
>>> m = '(mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])'
>>> picture(f'(draw {m} :fragment (fn [f i] (rgb 1.0 1.0 1.0)))', 4, 2)
'4x2[0.0;1.0;0.375;0.0|0.0;0.375;0.0;0.0]'
>>> picture(f'(draw {m} :size (rel 0.5) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))', 4, 2)
'2x1[0.3125;0.0625]'
```

Mit `:into` beginnt das Ziel mit dem Inhalt von `z`: Weiß über Blau, wo das Dreieck 6 von 16 Probepunkten deckt, ist im Mittel (0.375, 0.375, 1.0, 1.0); wo es nichts deckt, bleibt Blau. `z` selbst bleibt, wie es ist:

```pycon
>>> m = '(mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])'
>>> blau = '(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 0.0 0.0 1.0)))'
>>> picture(f'(let [z {blau}] (draw {m} :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))', 2, 2, None)
'2x2[(1.0 1.0 1.0 1.0);(0.375 0.375 1.0 1.0)|(0.375 0.375 1.0 1.0);(0.0 0.0 1.0 1.0)]'
>>> picture(f'(let [z {blau} y (draw {m} :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0)))] z)', 2, 2, None)
'2x2[(0.0 0.0 1.0 1.0);(0.0 0.0 1.0 1.0)|(0.0 0.0 1.0 1.0);(0.0 0.0 1.0 1.0)]'
```

Ein Record aus Rastern, wie `draw` ihn gibt ([[DRAW-38]]), ist ein Ziel wie ein Raster aus `Color`; jedes Feld beginnt mit seinem Inhalt. Hier deckt das Dreieck in beiden Zeichnungen dieselben Probepunkte; das Feld aus einem Enum hat einen Probepunkt und überall den ersten Fall ([[DRAW-24]], [[DRAW-44]]), das Feld aus `Vec2` mischt die Lage (1, 1) über die Lage (0.5, 0.25), die das erste `draw` zu 6 von 16 schon in die Texel der Diagonale gemittelt hat ([[DRAW-50]]):

```pycon
>>> picture('''(defenum Art (Leer) (Voll))
... (defrecord Teil (art Art) (lage Vec2))
... (let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
...       z (draw m :blend :replace :fragment (fn [f i] (Teil :art (Voll) :lage (vec2 0.5 0.25))))]
...   (draw m :into z :blend :replace :fragment (fn [f i] (Teil :art (Leer) :lage (vec2 1.0 1.0)))))''', 2, 2)
'(:art 2x2[(Leer);(Leer)|(Leer);(Leer)] :lage 2x2[(1.0 1.0);(0.4921875 0.43359375)|(0.4921875 0.43359375);(0.0 0.0)])'
```

In ein Raster aus `Float` mischt `:fragment` nur eine `Float`; eine `Color` dort ist `E-ZEICHNEN-08` ([[DRAW-93]]):

```fuga finding=E-ZEICHNEN-08@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into (generate (rel 1.0) (fn [p] 0.5)) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Ohne Bezugsgröße ist das Ziel ohne `:size` und `:into` `E-GROESSE-02`, wie `(rel 1.0)` selbst ([[RASTER-17]]); mit einer Bezugsgröße meldet der Prüfer nichts:

```fuga finding=E-GROESSE-02@1
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

```fuga clean size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Ein Ziel in drei Dimensionen ist `E-ZEICHNEN-09` ([[DRAW-94]]); hier ist das Raster aus `:into` dazu eines aus `Float`, in das keine `Color` mischt ([[DRAW-93]]):

```fuga finding=E-ZEICHNEN-09@1
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :size (vox 2 2 1) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

```fuga finding=E-ZEICHNEN-08@1,E-ZEICHNEN-09@1
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into (generate (vox 2 2 1) (fn [p] 0.5)) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Eine Größe, die keine ist, und ein Ziel, das kein Raster ist, passen nicht zu dem, was der Satz nennt; der Prüfer kennt die Typen der Raster nicht, und das Modell hält an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :size 2.0 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

```fuga clean open=raster-signatures
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into 2.0 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Ebenso, wo `:depth true` ein Ziel ohne Feld `depth` trifft, das der Text nicht zeigt ([[DRAW-51]]):

```fuga clean open=raster-signatures size=2x2
(let [z (let [y (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))] y)]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

Mit dem Feld zeichnet es, auch in ein Ziel aus einem Texel; die Tiefe bleibt die des ersten `draw` ([[DRAW-50]]):

```fuga clean value=1x1[8.0] size=1x1
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
      b (draw m :into z :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0)))]
  b.depth)
```

## Modell

Ohne `:size` und `:into` misst die Regel das Ziel wie [[RASTER-17]] ein `(rel k)`: im Beispiel ohne `size=` und, wo niemand eine Größe nennt, ohne Ausgang. Wie dort gibt ein Beispiel ohne Attribut dem Prüfer die Größe `()`, die Treiber geben `None`, und mit `output` meldet die Regel dann nichts:

```pycon
>>> facts = gather(read('(output main (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0))))'))
>>> facts.size = None
>>> list(RULES['DRAW-22'](facts))
[]
>>> facts.size = ()
>>> [(f.code, f.line) for f in RULES['DRAW-22'](facts)]
[('E-GROESSE-02', 1)]
```

Im Lauf braucht das Modell dort die Größe des Ausgangs und hält an (Kasten `output-size` in [[67-rasters]]):

```pycon
>>> run_program(read('(output main (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0))))'), 1)
Traceback (most recent call last):
    ...
NotModelled: output-size: draw in Zeile 1
```

Wie [[RASTER-17]] misst die Regel einen `defop` an der Island, die ihn aufruft ([[RASTER-62]]): einen, den `main` aufruft, an `main`, und der Befund steht an der Zeile des `draw` ([[RASTER-63]]); einen, den keine Island aufruft, misst sie nicht ([[RASTER-64]]):

```fuga finding=E-GROESSE-02@1
(defop bild [(x Float)] -> Float (let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))] x))
(bild 1.0)
```

```python
@rule('DRAW-22')
def target_without_size(facts):
    if facts.size == () or facts.size is None and not facts.notes.get('outputs'):
        for node in calls_of(facts, lambda head: head in ('draw', 'draw-strokes')):
            parts = call_parts(node)
            if parts is None or ':size' in parts[1] or ':into' in parts[1] or not measured_at_main(node, facts):
                continue
            yield Finding('E-GROESSE-02', node.line, f'{node.items[0].text} ohne :size und :into misst sein Ziel an der Bezugsgröße der Island: :size, :into oder einen Ausgang')


def target_of(options, node, run):
    """The target as it begins (DRAW-24, DRAW-50): with :into a new raster with its content, else a new one of the size
    :size or (rel 1.0), empty. A value of :fragment of a type the checker does not know the model does not draw, and
    one that with :depth true has no name or a field depth where the text does not show :depth true (DRAW-87, DRAW-88);
    for both it stops (box raster-signatures)."""
    depth = options.get(':depth') is True
    blend = blend_of(options, node)
    drawn = run.types[(TARGET, written(node.path))]
    if None in drawn.values() or depth and ('depth' in drawn or drawn.get(None, 'Color') != 'Color'):
        not_modelled('raster-signatures', f'{node.items[0].text} in Zeile {node.line}: was :fragment gibt, sieht der Prüfer nicht')
    if ':into' in options:
        return canvas_from(options[':into'], drawn, depth, blend, node)
    size = options[':size'] if ':size' in options else Size(tuple(reference_size(node, run)))       # (rel 1.0) is the reference size
    if not (isinstance(size, Size) and len(size.dims) == 2):    # three axes too, where the checker does not see them (DRAW-94)
        not_modelled('raster-signatures', f'{node.items[0].text} in Zeile {node.line} mit der Größe {show_value(size)}')
    far = dict(options[':camera'].fields)['far'] if ':camera' in options else CANVAS.far
    return empty_canvas(size.dims, drawn, depth, far, blend)


def canvas_from(z, drawn, depth, blend, node):
    """A new raster with the content of z: each probe begins with the value of its texel, and with :depth true with
    the depth from the field depth of z (DRAW-50); the value of :fragment mixes into the fields of z that DRAW-91 names,
    and the others stay as they are. At a value that is no raster of two axes or record of such, the model stops (box
    raster-signatures), also where E-ZEICHNEN-07, E-ZEICHNEN-08 or E-ZEICHNEN-09 has no finding (DRAW-51, DRAW-92,
    DRAW-93, DRAW-94)."""
    fields = dict(z.fields) if isinstance(z, Layers) else {None: z} if isinstance(z, Raster) and z.texels else {}
    size = next(iter(fields.values())).size if fields else ()     # draw gives every field the size of its target
    if len(size) != 2:
        not_modelled('raster-signatures', f'{node.items[0].text} in Zeile {node.line} zeichnet in {show_value(z)}')
    depths = fields.pop('depth', None) if depth else None
    if depth and depths is None:
        not_modelled('raster-signatures', f'{node.items[0].text} in Zeile {node.line}: das Ziel hat kein Feld depth')
    kinds = into_fields(fields, drawn, node)
    return Canvas(size, kinds, {name: [probes_of(v) for v in fields[name].texels] for name in kinds},
                  [probes_of(d) for d in depths.texels] if depth else None, blend,
                  {name: r for name, r in fields.items() if name not in kinds},
                  None if isinstance(z, Raster) else tuple(name for name, _ in z.fields))


def probes_of(v):
    """The 16 probes of a texel and its middle, each with the value v (DRAW-40)."""
    return [v] * MIDDLE + [v]


def kind_of(texel):
    """The kind of a field by one of its texels that is no case of an enum (same_kind in DRAW-91)."""
    if isinstance(texel, Vector):
        return f'Vec{len(texel.components)}'
    return {bool: 'Bool', int: 'Int', float: 'Float', Color: 'Color'}[type(texel)]


def empty_canvas(size, kinds, depth, far, blend):
    """An empty target with the fields of the value of :fragment; with :depth true the field depth first, and a value
    without a name in the field color (DRAW-48)."""
    texels = range(size[0] * size[1])
    if depth:
        kinds = {'color' if name is None else name: kind for name, kind in kinds.items()}
    order = None if list(kinds) == [None] else ('depth',) * depth + tuple(kinds)
    return Canvas(size, kinds, {name: [probes_of(empty(kind)) for _ in texels] for name, kind in kinds.items()},
                  [probes_of(far) for _ in texels] if depth else None, blend, {}, order)
```
