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

TODO

## Modell

```python
READ_AT = {'texel': {'Texture': Con('IVec2'), 'Volume': Con('IVec3')}, 'sample': {'Texture': Con('Vec2'), 'Volume': Con('Vec3')}}


@raster_typer('texel', 'sample')
def type_texel_read(node, t):
    head, ((r, at), options) = node.items[0].text, call_parts(node)
    got, texel = type_of(r, t), t.var(node.line, left=WAITS)
    t.expect(by_raster(READ_AT[head], got, AN_IMAGE, node, t, r), type_of(at, t), at, f'die Lage von {head}')
    t.give_up(*[type_of(v, t) for v in options.values()])
    t.known(got, lambda: t.becomes(seen(got, t).args[0], texel, node) if shape(got) else t.give_up(texel))
    return Con('GpuValue', (texel,))
```
