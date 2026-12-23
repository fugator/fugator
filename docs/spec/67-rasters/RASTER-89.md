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

TODO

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
    size, value = [evaluate(a, env, in_gpu_body(run)) for a in node.items[1:]]
    return raster(size.dims, [value] * math.prod(size.dims))
```
