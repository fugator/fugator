---
type: rule
id: GPU-75
title: "Ein Raster und ein Pool auf der GPU aus etwas anderem"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0111]]"
---
# GPU-75 Ein Raster und ein Pool auf der GPU aus etwas anderem

> Ein Raster und ein Pool auf der GPU aus etwas anderem als Texel-Typen sind `E-TYP-09`, wo keine andere Regel dort einen Code nennt.

TODO

## Modell

```python
def texel_variables(typ, sig):
    """The type variables that stand behind Texture, Volume or GpuValue in this type of a signature."""
    typ = resolved(typ)
    behind = variables_in(typ.args[0], sig) if shape(typ) else set()
    return behind.union(*(texel_variables(part, sig) for part in typ.args))


def texel_variables_of(sig):
    return set().union(*(texel_variables(typ, sig) for typ in [*sig.positional, *(typ for typ, value in sig.named.values()), sig.result]))


def only_texels(typ, node, t):
    """What stands as the texels of a raster at this node is a texel type, or a type variable the signature of its defop puts
    behind Texture, Volume or GpuValue (RASTER-88). Where the delegate of a generate makes its value there, or gives a
    String or a list, GPU-29, GPU-41 and GPU-74 name the code (RASTER-82)."""
    whole = seen(typ, t)
    part = no_texel(whole, t)
    if part is None or node.items[0].text == 'generate' and whole.name in ('String', 'List'):
        return
    if any(lies_in(node.path, place) and part.name in texel_variables_of(sig) for place, sig in t.signatures.items()):
        return
    t.report('E-TYP-09', node.line, f'ein Texel hat einen Texel-Typ, nicht {show_type(part)}')


def texels_written(typ, node, t):
    """(Texture T), (Volume T) and (GpuValue T) as they are written; what the program defines is known only later."""
    if shape(typ) and not is_variable(typ.args[0]):
        t.at_end.append(lambda: only_texels(typ.args[0], node, t))


WRITTEN.append(texels_written)
```
