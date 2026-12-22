---
type: rule
id: DRAW-21
title: "draw"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-21 `draw`

> `draw` ist ein eingebauter Operator: `(draw g …)` zeichnet das Mesh `g`, wie seine Kamera es sieht, in ein Raster und ergibt dieses Raster.

Satz N14, aus N7 von [[ADR-0092]] ([[ADR-0094]]). Das Dreieck mit den Ecken (−1, 1), (1, 1) und (−1, −1) deckt auf einem Ziel von 2 × 2 Texeln die obere linke Hälfte; das Texel oben links ganz, die beiden an der Diagonalen zu 6 von 16 Probepunkten ([[DRAW-41]]), in Weiß:

```pycon
>>> picture('(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))', 2, 2)
'2x2[1.0;0.375|0.375;0.0]'
```

`draw` nimmt ein Mesh und benannte Angaben; ohne Mesh, mit einer Angabe, die es nicht hat, oder mit einem zweiten Argument ohne Namen ist es `E-AUFRUF-01` ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@1 size=2x2
(draw :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

```fuga finding=E-AUFRUF-01@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :pinsel 2.0)
```

Eine Liste ist kein Mesh; wer sie übergibt, übergibt eine Sammlung, wo ein Element erwartet wird ([[COLL-15]]):

```fuga finding=E-TYP-06@1 size=2x2
(draw [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)] :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Das Ergebnis ist ein Raster: Als Bedingung eines `if` liegt es auf der Ebene seiner Form ([[GPU-30]]):

```fuga finding=E-LIFT-01@1 size=2x2
(if (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0))) 1 2)
```

Mit `:depth false` ist es dasselbe Raster. Mit `:depth true` ist es ein Record aus Rastern ([[DRAW-48]]), dessen Typ der Prüfer nicht kennt, und das Modell hält im Lauf an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga finding=E-LIFT-01@1 size=2x2
(if (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth false :fragment (fn [f i] (rgb 1.0 1.0 1.0))) 1 2)
```

```fuga clean open=raster-signatures size=2x2
(if (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0))) 1 2)
```

Das Raster hat die zwei Achsen des Ziels, es ist eine Textur: `readback` gibt dafür den Hinweis auf die Kosten ([[GPU-60]]), und den Typ `Image` kennt das Modell nicht ([[GPU-51]]):

```fuga finding=W-HINWEIS-11@1 open=library size=2x2
(readback (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0))) (rgb 0.0 0.0 0.0))
```

## Modell

Die Typen der Angaben, die `draw` und `draw-strokes` teilen: `:blend` ist ein Keyword, `:order` eine Funktion von der Instanz zu einer Zahl, `:depth` ein `Bool`, `:camera` eine Kamera; `:size` und `:into` sind Größen und Raster, deren Typen der Prüfer nicht kennt.

```python
@typer('draw')
def type_draw(node, t):
    parts = named_call('draw', node, t, 1, (), DRAW_OPTIONS)
    if parts is None:
        return RASTER
    (g,), options = parts
    typed = {word: type_of(value, t) for word, value in options.items()}
    vertex, value = t.var(node.line), t.var(node.line)
    t.expect(Con(MESH, (vertex,)), type_of(g, t), node.line, 'das Mesh von draw')
    instance = instance_type(typed, node, t)
    type_options(typed, instance, node, t)
    type_slots(typed, vertex, instance, value, node, t)
    t.facts.note('drawn', (node, value))
    return RASTER


def type_options(typed, instance, node, t):
    for word, want in ((':blend', KEYWORD), (':depth', BOOL), (':camera', CAMERA),
                       (':order', fn_type([instance], t.var(node.line, number=True)))):
        if word in typed:
            t.expect(want, typed[word], node.line, f'{word} von {node.items[0].text}')


@form('draw')
def eval_draw(node, env, run):
    g = evaluate(call_parts(node)[0][0], env, run)
    options = draw_options(node, env, run)
    canvas = target_of(options, node, run)
    view = view_for(options.get(':camera'), node)
    if view is not None:
        for i in instances_in_order(instances_of(options, node), options, run, node):
            for triangle in triangles([placed_vertex(v, i, options, run, node) for v in g.vertices]):
                paint(canvas, view, [triangle_part(triangle, i, view, canvas, options, run, node)])
    return finished(canvas)


def flat(node, facts, seen):
    """What the text shows of the value of draw and draw-strokes (66-gpu): a texture, without :depth true."""
    parts = call_parts(node)
    depth = None if parts is None else parts[1].get(':depth')
    return 2 if depth is None or text_of(depth) == 'false' else None


GPU_FORMS['draw'] = flat
ON_GPU.add('draw')        # with :depth true too: the depth and the colour lie on the GPU
```
