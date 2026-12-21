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

Ein anderes Ziel als ein Raster aus `Color` oder ein solcher Record, etwa ein Raster aus `Float`, in das `:fragment` eine `Color` mischt, kennt kein Satz; dort hält das Modell an ([[NR-03]]):

```fuga clean open=NR-03 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into (generate (rel 1.0) (fn [p] 0.5)) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Ohne Bezugsgröße ist das Ziel ohne `:size` und `:into` `E-GROESSE-02`, wie `(rel 1.0)` selbst ([[RASTER-17]]); mit einer Bezugsgröße meldet der Prüfer nichts:

```fuga finding=E-GROESSE-02@1
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

```fuga clean size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Ein Ziel in drei Dimensionen kennt kein Satz; dort hält das Modell an ([[NR-04]]):

```fuga clean open=NR-04
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :size (vox 2 2 1) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

```fuga clean open=NR-04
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

Wie [[RASTER-17]] hält das Modell im Körper eines `defop`, den keine Island aufruft, an ([[NR-06]]); einen `defop`, den `main` aufruft, misst es an `main`, und der Befund steht an der Zeile des `draw`:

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
            if parts is None or ':size' in parts[1] or ':into' in parts[1] or in_other_island(node, facts):
                continue
            if in_uncalled_defop(node, facts):
                leave_open(facts, 'NR-06', f'ein Ziel ohne :size und :into in Zeile {node.line} steht in einem defop, das keine Island aufruft')
            else:
                yield Finding('E-GROESSE-02', node.line, f'{node.items[0].text} ohne :size und :into misst sein Ziel an der Bezugsgröße der Island: :size, :into oder einen Ausgang')


def target_of(options, node, run):
    """The target as it begins (DRAW-24, DRAW-50): with :into a new raster with its content, else a new one of the size
    :size or (rel 1.0), empty."""
    depth = options.get(':depth') is True
    blend = options[':blend'].text if ':blend' in options else ':over'
    if ':into' in options:
        return canvas_from(options[':into'], depth, blend, node)
    size = options[':size'] if ':size' in options else Size(tuple(run.size))       # (rel 1.0) is the reference size
    if isinstance(size, Size) and len(size.dims) == 3:
        open_question('NR-04', f'{node.items[0].text} in Zeile {node.line} zeichnet in ein Raster mit drei Achsen')
    if not (isinstance(size, Size) and len(size.dims) == 2):
        not_modelled('raster-signatures', f'{node.items[0].text} in Zeile {node.line} mit der Größe {show_value(size)}')
    kinds = run.types[(TARGET, written(node.path))]
    far = dict(options[':camera'].fields)['far'] if ':camera' in options else CANVAS.far
    return empty_canvas(size.dims, kinds, depth, far, blend)


def canvas_from(z, depth, blend, node):
    """A new raster with the content of z: each probe begins with the value of its texel, and with :depth true with
    the depth from the field depth of z (DRAW-50). A raster of Color or a record of rasters as draw gives it; at a
    raster with three axes NR-04, at one of other texels NR-03, where the value of :fragment cannot fit it; at any other
    value the model stops (box raster-signatures), also where E-ZEICHNEN-07 has no finding (DRAW-51)."""
    if isinstance(z, Raster) and len(z.size) == 3:
        open_question('NR-04', f'{node.items[0].text} in Zeile {node.line} zeichnet in ein Raster mit drei Achsen')
    if isinstance(z, Raster) and z.size and z.texels and isinstance(z.texels[0], Color):
        fields = {None: z}
    elif isinstance(z, Layers):
        fields = dict(z.fields)
    elif isinstance(z, Raster):
        open_question('NR-03', f'{node.items[0].text} in Zeile {node.line} zeichnet in {show_value(z)}, dessen Texel keine Color sind')
    else:
        not_modelled('raster-signatures', f'{node.items[0].text} in Zeile {node.line} zeichnet in {show_value(z)}')
    depths = fields.pop('depth', None) if depth else None
    if depth and depths is None:
        not_modelled('raster-signatures', f'{node.items[0].text} in Zeile {node.line}: das Ziel hat kein Feld depth')
    if depth and list(fields) == ['color'] and isinstance(fields['color'].texels[0], Color):
        fields = {None: fields['color']}                  # the field color of a Color (DRAW-48)
    size = next(iter(fields.values())).size              # draw gives every field the size of its target
    return Canvas(size, {name: kind_of(r.texels[0]) for name, r in fields.items()},
                  {name: [probes_of(v) for v in r.texels] for name, r in fields.items()},
                  [probes_of(d) for d in depths.texels] if depth else None, blend)


def probes_of(v):
    """The 16 probes of a texel and its middle, each with the value v (DRAW-40)."""
    return [v] * MIDDLE + [v]


def kind_of(texel):
    """The kind of a field by one of its texels."""
    if isinstance(texel, Case):
        return ('enum', None)
    if isinstance(texel, Vector):
        return f'Vec{len(texel.components)}'
    return {bool: 'Bool', int: 'Int', float: 'Float', Color: 'Color'}[type(texel)]


def empty_canvas(size, kinds, depth, far, blend):
    texels = range(size[0] * size[1])
    return Canvas(size, kinds, {name: [probes_of(empty(kind)) for _ in texels] for name, kind in kinds.items()},
                  [probes_of(far) for _ in texels] if depth else None, blend)
```
