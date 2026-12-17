---
type: rule
id: RASTER-09
title: "generate ist die Grundform"
status: decided
source: "E9 Regel 6"
decisions:
  - "[[ADR-0058]]"
---
# RASTER-09 generate ist die Grundform

> `generate` ist die Grundform: `(generate größe (fn [p] …))`, Delegate rein, `p` mit `.px`, `.uv`/`.uvw`, `.size`.

Der Satz aus E9 Regel 6, wörtlich ([[ADR-0058]], Z1.25). Der Delegate bekommt für jeden Texel `p` ([[RASTER-10]], [[RASTER-11]]) und gibt den Texel:

```fuga clean value=2x1[0.25;0.75] size=2x1
(generate (rel 1.0) (fn [p] p.uv.x))
```

Dass der Delegate rein ist, sagt [[RASTER-14]]. Ein Texel ist eine Zahl oder ein `Bool`, ein Wert auf der GPU gilt dabei als sein einer Texel ([[GPU-12]]). Ein Vektor als Texel ist ein Typ der Bibliothek, und das Modell hält an; ein Raster als Texel nimmt `generate` nicht, was dann gilt, sagen die Typen:

```fuga clean open=library size=2x1
(generate (rel 1.0) (fn [p] p.uv))
```

```fuga clean open=raster-signatures size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (generate (rel 1.0) (fn [p] a)))
```

Ein `Int` an einem Texel und ein `Float` an einem anderen gibt der Delegate nicht: Die Zweige eines `if` haben einen Typ ([[IF-01]], [[TYPE-04]]), und die `1` ist dort ein `Float` ([[NUM-08]]):

```fuga clean value=2x1[1.0;2.0] size=2x1
(generate (rel 1.0) (fn [p] (if (< p.px.x 1) 1 2.0)))
```

## Modell

```python
def texel_value(value, node):
    """What a delegate gives for one texel: a number or a Bool; a value on the GPU is its one texel."""
    if isinstance(value, Raster) and not value.size:
        value = value.texels[0]
    if isinstance(value, Vector):
        not_modelled('library', f'{node.items[0].text} in Zeile {node.line} mit einem Vektor als Texel')
    if not isinstance(value, (bool, int, float)):
        not_modelled('raster-signatures', f'{node.items[0].text} in Zeile {node.line} mit dem Texel {show_value(value)}')
    return value
```
