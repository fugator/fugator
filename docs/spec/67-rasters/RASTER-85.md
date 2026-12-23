---
type: rule
id: RASTER-85
title: "Was select nimmt und gibt"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-85 Was select nimmt und gibt

> `select` ist ein Texel-Operator: Es nimmt ein `Bool` und zwei Werte desselben Texel-Typs und gibt einen Wert dieses Typs.

TODO

## Modell

```python
@raster_typer('select')
def type_select(node, t):
    args = [type_of(a, t) for a in node.items[1:]]
    condition, one, other = [texel_view(got, t) for got in args]
    t.expect(BOOL, condition, node.items[1], 'die Bedingung von select')
    if not t.expect(one, other, node.items[3], 'die beiden Werte von select'):
        return ANY
    t.known(one, lambda: only_texels(one, node, t))
    return per_texel(one, args, node, t)
```
