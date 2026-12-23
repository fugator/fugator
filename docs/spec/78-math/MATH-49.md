---
type: rule
id: MATH-49
title: "`paper-grain`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Welche Texel ein Raster hat, sieht der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]): Ein Argument, das kein Raster ist, ist `E-TYP-09`; ein Raster mit anderen Texeln als `Color` oder mit drei Achsen hält das Modell im Lauf an."
---
# MATH-49 `paper-grain`

> `(paper-grain img k)` nimmt eine `(Texture Color)` und eine `Float` und gibt eine `(Texture Color)` derselben Größe.

Satz N45 zu P16 ([[ADR-0107]]). `paper-grain` dunkelt jeden Texel eines Bilds je nach einem feinen Rauschen ab, wie Papier, das die Farbe in seinen Tälern dünner annimmt ([[MATH-50]], [[MATH-51]]). SZ-16 und 15-strich-leben schreiben es als letzten Schritt einer Kette, `(|> … (paper-grain 0.15))`. Ein Bild aus `draw` hat die Größe der Bezugsgröße ([[DRAW-21]]); hier ein weißes von 2 × 2 Texeln, gezeigt mit `picture` ([[76-camera]]):

```pycon
>>> weiss = '(draw (mesh [(vec2 -4.0 -4.0) (vec2 8.0 -4.0) (vec2 -4.0 8.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))'
>>> picture(f'(|> {weiss} (paper-grain 0.5 :scale 2.0))', 2, 2, None)
'2x2[(0.8125 0.8125 0.8125 1.0);(0.625 0.625 0.625 1.0)|(0.75 0.75 0.75 1.0);(0.625 0.625 0.625 1.0)]'
```

Mit k gleich 0 bleibt das Bild, wie es war:

```pycon
>>> weiss = '(draw (mesh [(vec2 -4.0 -4.0) (vec2 8.0 -4.0) (vec2 -4.0 8.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))'
>>> picture(f'(paper-grain {weiss} 0.0)', 2, 2, None)
'2x2[(1.0 1.0 1.0 1.0);(1.0 1.0 1.0 1.0)|(1.0 1.0 1.0 1.0);(1.0 1.0 1.0 1.0)]'
```

```fuga finding=E-TYP-09@1
(paper-grain (rgb 1 1 1) 0.5)
```

```fuga finding=E-TYP-09@3 size=2x2
(let [bild (draw (mesh [(vec2 -4.0 -4.0) (vec2 8.0 -4.0) (vec2 -4.0 8.0)])
                 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (paper-grain bild (floor-int 1.5)))
```

```fuga finding=E-TYP-09@3 size=2x2
(let [bild (draw (mesh [(vec2 -4.0 -4.0) (vec2 8.0 -4.0) (vec2 -4.0 8.0)])
                 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (paper-grain bild 0.5 :scale (floor-int 400.0)))
```

```fuga finding=E-AUFRUF-01@3 size=2x2
(let [bild (draw (mesh [(vec2 -4.0 -4.0) (vec2 8.0 -4.0) (vec2 -4.0 8.0)])
                 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (paper-grain bild 0.5 :seed 1))
```

Ein Raster aus Zahlen ist keine `(Texture Color)`; das Modell hält dort an:

```fuga clean open=raster-signatures size=2x1
(paper-grain (generate (rel 1.0) (fn [p] p.uv.x)) 0.5)
```

## Modell

```python
@typer('paper-grain')
def type_paper_grain(node, t):
    parts = named_call('paper-grain', node, t, 2, (), (':scale',))
    if parts is None:
        return RASTER
    img, k = (type_of(a, t) for a in parts[0])
    t.known(img, lambda: is_raster(seen(img, t)) or seen(img, t) == ANY or mismatched('paper-grain', seen(img, t), parts[0][0], t))
    t.expect(FLOAT, k, parts[0][1], 'paper-grain')
    if ':scale' in parts[1]:
        t.expect(FLOAT, type_of(parts[1][':scale'], t), parts[1][':scale'], ':scale von paper-grain')
    return RASTER


GPU_FORMS['paper-grain'] = flat


@form('paper-grain')
def eval_paper_grain(node, env, run):
    (img, k), options = named_values(node, env, run)
    if len(img.size) != 2 or not all(isinstance(c, Color) for c in img.texels):
        not_modelled('raster-signatures', f'paper-grain in Zeile {node.line} über {show_value(img)}')
    s = options.get(':scale', 400.0)
    return Raster(img.size, tuple(grained(c, k, grain_at(i, img.size, s)) for i, c in enumerate(img.texels)))
```
