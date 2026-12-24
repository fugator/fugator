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
'2x2[(Teil :art (Leer) :lage (1.0 1.0));(Teil :art (Leer) :lage (0.4921875 0.43359375))|(Teil :art (Leer) :lage (0.4921875 0.43359375));(Teil :art (Leer) :lage (0.0 0.0))]'
```

Ein Raster aus Records ist auch ein Record aus Rastern ([[RASTER-08]]) und bleibt als Ziel, was es ist, auch mit einem einzigen Texel und einem einzigen Feld, hier 6 von 16 Probepunkten 1.0 über 0.5:

```pycon
>>> picture('''(defrecord K (a Float))
... (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into (generate (rel 1.0) (fn [p] (K :a 0.5)))
...   :blend :replace :fragment (fn [f i] (K :a 1.0)))''', 1, 1)
'1x1[(K :a 0.6875)]'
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

Eine Größe, die keine ist, und ein Ziel, das kein Raster ist, passen nicht zu dem, was der Satz nennt:

```fuga finding=E-TYP-09@1
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :size 2.0 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

```fuga finding=E-TYP-09@1
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into 2.0 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Trifft `:depth true` ein Ziel ohne Feld `depth`, ist es `E-ZEICHNEN-07`, auch wo ein `let` dazwischen steht ([[DRAW-51]]):

```fuga finding=E-ZEICHNEN-07@2 size=2x2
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

Ein Name daneben bekommt dann keinen Befund, der daraus folgt ([[TYPE-20]]), auch wo nur der Aufruf sagt, was `r` ist:

```fuga finding=E-TYP-09@1 size=2x2
(let [d (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into 2.0 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
      g (fn [r] r)]
  (g d))
```

```fuga finding=E-TYP-09@1 size=2x2
(let [d (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (+ 1 true)))
      g (fn [r] r)]
  (g d))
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


def target_type(typed, value, node, t):
    """The type of what draw and draw-strokes give: of the target from :into (DRAW-91), else a raster from the type of the
    value of :fragment (DRAW-37, DRAW-84, DRAW-100), or with :depth true a record of rasters (DRAW-48). Where :depth is
    neither true nor false in the text, no sentence says the type (NR-150)."""
    options, out = call_parts(node)[1], t.var(node.line, left=WAITS)
    if ':size' in typed:
        by_raster({name: UNIT_TYPE for name in SIZES}, typed[':size'], A_SIZE, node, t, options[':size'])
    unsaid = ':depth' in typed and text_of(options[':depth']) not in ('true', 'false')
    if unsaid:
        leave_open(t.facts, 'NR-150', f':depth an {node.items[0].text} in Zeile {node.line} steht erst im Lauf fest')

    def from_target():
        whole = seen(typed[':into'], t)
        if whole.name in ('Texture', LAYERS):
            t.becomes(whole, out, node)
            return
        if whole.name not in ('Volume', ANY.name):                    # a volume is E-ZEICHNEN-09 (DRAW-94)
            t.report('E-TYP-09', t.origin(options[':into']).line, f':into von {node.items[0].text} braucht ein Raster, nicht {show_type(whole)}')
        t.give_up(out)

    def from_value():
        texel = seen(off_gpu(value, t), t)
        fields = with_depth(node, fields_drawn(texel, t))
        if unsaid or ANY in fields.values():
            t.give_up(out)
        else:
            t.becomes(layers_type(fields) if depth_true(node) else Con('Texture', (texel,)), out, node)
    t.known(typed.get(':into', value), from_target if ':into' in typed else from_value)
    return out


def with_depth(node, fields):
    """The fields of a new target: with :depth true the field depth first, and a value without a name in the field color (DRAW-48)."""
    return {'depth': FLOAT} | {'color' if name is None else name: typ for name, typ in fields.items()} if depth_true(node) else fields


def target_of(options, node, run):
    """The target as it begins (DRAW-24, DRAW-50): with :into a new raster with its content, else a new one of the size
    :size or (rel 1.0), empty."""
    depth, blend = options.get(':depth') is True, blend_of(options, node)
    drawn, record = run.types[(TARGET, written(node.path))]
    if ':into' in options:
        return canvas_from(options[':into'], drawn, depth, blend, run)
    size = options[':size'] if ':size' in options else Size(tuple(reference_size(node, run)))       # (rel 1.0) is the reference size
    far = dict(options[':camera'].fields)['far'] if ':camera' in options else CANVAS.far
    return empty_canvas(size.dims, drawn, depth, far, blend, record)


def canvas_from(z, drawn, depth, blend, run):
    """A new raster with the content of z: each probe begins with the value of its texel, and with :depth true with
    the depth from the field depth of z (DRAW-50); the value of :fragment mixes into the fields of z that DRAW-91 names,
    and the others stay as they are. A raster of records is a record of rasters too (RASTER-08)."""
    record = z.texels[0] if isinstance(z, Raster) and isinstance(z.texels[0], Record) else None
    names = None if isinstance(z, Raster) and record is None else tuple(name for name, _ in (record or z).fields)
    fields = {None: z} if names is None else {name: field_of(z, name, run) for name in names}
    depths = fields.pop('depth') if depth else None
    kinds = into_fields(fields, drawn)
    return Canvas(next(iter(fields.values())).size, kinds, {name: [probes_of(v) for v in fields[name].texels] for name in kinds},
                  [probes_of(d) for d in depths.texels] if depth else None, blend,
                  {name: r for name, r in fields.items() if name not in kinds}, names, record and record.name)


def probes_of(v):
    """The 16 probes of a texel and its middle, each with the value v (DRAW-40)."""
    return [v] * MIDDLE + [v]


def empty_canvas(size, kinds, depth, far, blend, record):
    """An empty target with the fields of the value of :fragment, a record of this name or None; with :depth true the field
    depth first, and a value without a name in the field color (DRAW-48)."""
    texels = range(size[0] * size[1])
    if depth:
        kinds = {'color' if name is None else name: kind for name, kind in kinds.items()}
    order = None if list(kinds) == [None] else ('depth',) * depth + tuple(kinds)
    return Canvas(size, kinds, {name: [probes_of(empty(kind)) for _ in texels] for name, kind in kinds.items()},
                  [probes_of(far) for _ in texels] if depth else None, blend, {}, order, None if depth else record)
```
