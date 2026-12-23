---
type: rule
id: RASTER-86
title: "Was rel, vox und size-of nehmen und geben"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-86 Was rel, vox und size-of nehmen und geben

> `rel` nimmt einen `Float`, `vox` drei `Int` und `size-of` eine Textur oder ein Volumen, und jedes gibt eine Größe.

TODO

## Modell

```python
@raster_typer('rel', 'vox', 'pixels')
def type_size(node, t):
    """pixels takes two Int (RASTER-65). That a number of a size lies on the CPU, RASTER-28 says."""
    head = node.items[0].text
    for a in node.items[1:]:
        t.expect(FLOAT if head == 'rel' else INT, texel_view(type_of(a, t), t), a, head)
    return SIZES['Volume' if head == 'vox' else 'Texture']


@raster_typer('size-of')
def type_size_of(node, t):
    return by_raster(SIZES, type_of(node.items[1], t), AN_IMAGE, node, t, node.items[1])
```
