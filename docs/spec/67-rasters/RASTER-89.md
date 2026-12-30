---
type: rule
id: RASTER-89
title: "fill"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-89 fill

> `(fill größe wert)` ist das Raster dieser Größe, dessen Texel alle `wert` sind; ein Wert auf der GPU gilt dabei als sein Texel.

Satz N7, die Antwort „A: Ja, (fill größe wert)“ auf Karte K4 ([[ADR-0111]]). 34 Dateien des Korpus schreiben es so, SZ-10 als `(output main (fill (rel 1.0) (* hell (rgb 1.0 0.5 0.2))))`.

```fuga clean value=2x1[0.5;0.5] size=2x1
(fill (rel 1.0) 0.5)
```

```fuga clean value=2x1[0.0;0.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (fill (size-of a) 0.0))
```

```pycon
>>> print(show_value(run_ticks(read('(fill (vox 2 1 1) (vec3 0 0 0))'), 1)[0][0]))
2x1x1[(0.0 0.0 0.0);(0.0 0.0 0.0)]
```

Als Startwert eines Nachbilds, wie in `projekt/lib/fx.fuga`:

```fuga finding=W-HINWEIS-39@2 value=2x1[0.25;0.75],2x1[0.25;0.75] size=2x1 ticks=2
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      x (max a (* 0.5 (prev x (fill (size-of a) 0.0))))]
  x)
```

Ein Wert auf der GPU braucht dafür kein `readback`:

```fuga clean value=2x1[0.5;0.5] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (fill (rel 1.0) (mean a :else 0.0)))
```

Holt ihn eins, ist er eine Zahl der CPU. Der Wert von `fill` steht auf oberster Ebene, nicht in einem GPU-Körper ([[GPU-49]]):

```fuga clean value=2x1[0.0;0.0],2x1[0.5;0.5] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (fill (rel 1.0) (readback (mean a :else 0.0) 0.0)))
```

Der Wert hat einen Texel-Typ ([[GPU-84]]) und ist kein Bild, die Größe eine Größe, und im GPU-Körper entsteht kein Raster ([[GPU-83]]):

```fuga finding=E-TYP-09@1 size=2x1
(fill (rel 1.0) "a")
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (fill (rel 1.0) a))
```

```fuga finding=E-TYP-09@1
(fill 2 1.0)
```

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (mean (fill (vox 2 1 1) 1.0) :else 0.0)))
```

```fuga finding=E-AUFRUF-01@1 size=2x1
(fill (rel 1.0))
```

Der Wert füllt jedes Texel, er ist also selbst kein Raster, auch wo ein `fn` ihn bekommt:

```fuga finding=E-TYP-09@3 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      f (fn [r] (fill (rel 1.0) r))]
  (f a))
```

## Modell

```python
CALLS['fill'] = 2, ()
SCANNERS['fill'] = scan_raster_call


@raster_typer('fill')
def type_fill(node, t):
    size, value = node.items[1:]
    texel = t.var(node.line, left=WAITS)
    type_of(size, t)
    t.expect(one_or_raster(node.line, texel), type_of(value, t), value, 'der Wert von fill')
    return raster_made(size, texel, node, t)


@form('fill')
def eval_fill(node, env, run):
    size, value = [evaluate(a, env, run) for a in node.items[1:]]
    return raster(size.dims, copies(ON_GPU[0](value), texels_in(size.dims)))      # of a value on the GPU its texel (GPU-79)
```
