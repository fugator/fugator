---
type: rule
id: RASTER-82
title: "Was generate nimmt und gibt"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-82 Was generate nimmt und gibt

> `generate` gibt ein Raster aus dem Typ, den sein Delegate gibt, mit der Dimension seiner Größe.

Satz N16 zu Punkt P2 ([[ADR-0111]], ohne Karte). Aus `(rel k)` und `(pixels x y)` kommt eine `Texture`, aus `(vox x y z)` ein `Volume`:

```fuga clean value=2x1[1.25;1.75] size=2x1
(defop heller [(b (Texture Float))] -> (Texture Float) (+ b 1.0))
(let [f (fn [groesse] (generate groesse (fn [p] p.uv.x)))]
  (heller (f (pixels 2 1))))
```

```fuga clean value=2x1x1[0.25;0.75]
(defop f [] -> (Volume Float) (generate (vox 2 1 1) (fn [p] p.uvw.x)))
(f)
```

Was der Delegate gibt, bestimmt die Texel, auch wo er hinter einem Namen steht oder das Ergebnis eines Aufrufs ist:

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [g (fn [p] p.uv.x)]
  (if true (generate (rel 1.0) g) (generate (rel 1.0) (fn [p] 0.5))))
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [mache (fn [] (fn [p] 1.0))]
  (if true (generate (rel 1.0) (mache)) (generate (rel 1.0) (fn [p] 1.0))))
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(defop weiss [(p t)] -> Float 1.0)
(generate (rel 1.0) weiss)
```

Was keine Größe ist und ein Delegate mit einer anderen Zahl von Parametern passen nicht:

```fuga finding=E-TYP-09@1
(generate 3 (fn [p] 1.0))
```

```fuga finding=E-TYP-09@1
(generate (vox 1 1 4) (fn [a p] 1.0))
```

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) 1.0)
```

`p` ist keine Funktion und kein Vektor, sondern hat die Felder aus [[RASTER-10]] und [[RASTER-11]]:

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (p 1)))
```

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (length p)))
```

Ein Raster, das der Delegate selbst anlegt und gibt, ist `E-GPU-04` ([[GPU-83]]) und nicht noch dazu `E-TYP-09`; ein fertiges ist kein Texel ([[RASTER-09]]):

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (fill (vox 2 1 1) 1.0)))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (generate (rel 1.0) (fn [p] a)))
```

Ein Wert auf der GPU gilt im Delegate als sein Texel ([[GPU-79]]):

```fuga clean value=2x1[0.5;0.5] size=2x1
(let [m (mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0)]
  (generate (rel 1.0) (fn [p] m)))
```

Auch wo das Raster vorher schon in eine Rechnung ging:

```fuga finding=E-TYP-09@3 size=2x1
(let [a (fill (rel 1.0) 0.5)
      b (* a 2.0)]
  (generate (rel 1.0) (fn [p] a)))
```

## Modell

```python
FIELDS_OF_PLACE = {PLACES['Texture']: {'px': Con('IVec2'), 'size': Con('IVec2'), 'uv': Con('Vec2')},
                   PLACES['Volume']: {'px': Con('IVec3'), 'size': Con('IVec3'), 'uvw': Con('Vec3')}}     # RASTER-10, RASTER-11
FIELD_TYPES.append(lambda whole, name, node, t: FIELDS_OF_PLACE.get(whole, {}).get(name))


@raster_typer('generate')
def type_generate(node, t):
    """The size says which place the delegate gets, and with the type the delegate gives, which raster comes out."""
    size, f = node.items[1:]
    texel = t.var(node.line, left=WAITS)
    place = by_raster(PLACES, type_of(size, t), A_SIZE, node, t, size)
    got = type_of(f, t)
    given = ANY if raster_there(f, t) else one_or_raster(node.line, texel)
    t.expect(fn_type([place], given), got, f, 'der Delegate von generate')
    return raster_made(size, texel, node, t)


def raster_there(delegate, t):
    """Does the delegate make a texture or a volume and give that? That it makes one GPU-29 or GPU-83 reports."""
    fn = bound_expression(delegate, t.facts) if is_name(delegate) else delegate
    value = t.origin(fn.items[-1]) if is_call(fn) else delegate
    made = built_in(value, t.facts)
    return made in ('generate', 'fill') or shape(t.types.get(value.path, ANY)) in ('Texture', 'Volume') and (
        made in MADE or any(value.path == n.path for n, items in t.lifts))
```
