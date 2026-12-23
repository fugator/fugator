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

TODO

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
    """Does the delegate make a texture or a volume and give that? That it makes one GPU-29 or GPU-74 reports."""
    fn = bound_expression(delegate, t.facts) if is_name(delegate) else delegate
    value = t.origin(fn.items[-1]) if is_call(fn) else delegate
    return (shape(t.types.get(value.path, ANY)) in ('Texture', 'Volume')
            and (built_in(value, t.facts) in ('generate', 'fill', *MADE) or any(value.path == n.path for n, items in t.lifts)))
```
