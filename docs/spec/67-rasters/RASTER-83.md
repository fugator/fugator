---
type: rule
id: RASTER-83
title: "Was texel und sample nehmen und geben"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-83 Was texel und sample nehmen und geben

> `texel` nimmt eine Lage aus ganzen Zahlen (`IVec2`, im Volumen `IVec3`), `sample` eine aus Kommazahlen (`Vec2`, im Volumen `Vec3`), und beide geben einen Texel als Wert auf der GPU.

Satz N17 zu Punkt P2 ([[ADR-0111]], ohne Karte): `texel` zählt Texel, `sample` misst von 0 bis 1 ([[RASTER-12]]). `a` ist `[0.25 0.75]`:

```fuga clean value=gpu[0.75] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (texel a (ivec2 1 0)))
```

```fuga clean value=gpu[0.5] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (sample a (vec2 0.5 0.5)))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (texel a (vec2 0.0 0.0)))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (sample a (ivec2 0 0)))
```

Im Volumen hat die Lage drei Komponenten:

```fuga clean value=[gpu[0.75]|gpu[0.5]]
(let [a (generate (vox 2 1 1) (fn [p] p.uvw.x))]
  [(texel a (ivec3 1 0 0)) (sample a (vec3 0.5 0.5 0.5))])
```

```fuga finding=E-TYP-09@2
(let [a (generate (vox 2 1 1) (fn [p] p.uvw.x))]
  (texel a (ivec2 1 0)))
```

```fuga finding=E-TYP-09@2
(let [a (generate (vox 2 1 1) (fn [p] p.uvw.x))]
  (sample a (vec2 0.5 0.5)))
```

Was gelesen wird, hat den Typ der Texel und ist auf oberster Ebene ein Wert auf der GPU ([[GPU-79]]):

```fuga finding=E-TYP-09@3 size=2x1
(defenum Stufe (Hoch) (Tief))
(let [a (generate (rel 1.0) (fn [p] (Hoch)))]
  (+ (texel a (ivec2 0 0)) 1.0))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  [(texel a (ivec2 0 0)) 1.0])
```

Nur ein Raster mit zwei oder drei Dimensionen hat Lagen:

```fuga finding=E-TYP-09@1
(texel 1.0 (ivec2 0 0))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [m (mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0)]
  (sample m (vec2 0.5 0.5)))
```

Was dort herauskäme, weiß der Prüfer dann nicht, und kein zweiter Befund folgt daraus ([[TYPE-20]]):

```fuga finding=E-TYP-09@2 size=2x1
(let [m (mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0)
      x (texel m (ivec2 0 0))]
  (and x true))
```

Was hinter `:edge` steht, prüft der Prüfer mit; hier ist die Summe falsch, und eine Randregel ist sie auch nicht ([[DATA-47]]):

```fuga finding=E-TYP-09@1,E-TYP-09@1 size=2x1
(texel (fill (rel 1.0) 0.5) (ivec2 0 0) :edge (+ 1 true))
```

## Modell

```python
READ_AT = {'texel': {'Texture': Con('IVec2'), 'Volume': Con('IVec3')}, 'sample': {'Texture': Con('Vec2'), 'Volume': Con('Vec3')}}


@raster_typer('texel', 'sample')
def type_texel_read(node, t):
    head, ((r, at), options) = node.items[0].text, call_parts(node)
    got, texel = type_of(r, t), t.var(node.line, left=WAITS)
    t.expect(by_raster(READ_AT[head], got, AN_IMAGE, node, t, r), type_of(at, t), at, f'die Lage von {head}')
    t.give_up(*[type_of(v, t) for v in options.values()])
    t.known(got, lambda: t.becomes(seen(got, t).args[0], texel, node) if shape(got) in READ_AT[head] else t.give_up(texel))
    return Con('GpuValue', (texel,))
```
