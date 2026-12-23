---
type: rule
id: RASTER-88
title: "Eine Typvariable hinter Texture, Volume und GpuValue"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-88 Eine Typvariable hinter Texture, Volume und GpuValue

> Hinter `Texture`, `Volume` und `GpuValue` steht eine Typvariable für einen Texel-Typ.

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


def texels_at_the_call(sig, fresh, node, t):
    """What a call gives such a type variable is a texel type."""
    for name in sorted(texel_variables_of(sig) & set(fresh)):
        t.known(fresh[name], lambda typ=fresh[name]: only_texels(typ, node, t))


ANSWERS.append(texels_at_the_call)
```
