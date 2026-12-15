---
type: rule
id: RASTER-30
title: "Ein Texel-Operator über Raster ist generate über ihre Größe"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# RASTER-30 Ein Texel-Operator über Raster ist generate über ihre Größe

> Ein Texel-Operator, der Raster bekommt, bedeutet `generate` über ihre gemeinsame Größe, mit dem Operator auf den Texeln an derselben Stelle; ein Wert der CPU und ein Raster mit null Dimensionen gelten dabei für jeden Texel.

Folgerung Z2 ([[ADR-0058]]); die Form des Satzes ist Lesart. Ein Wert der CPU gilt für jeden Texel:

```fuga clean value=2x2[2.0;3.0|4.0;5.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (+ a 1.0))
```

Ein Wert auf der GPU ebenso. Der Mittelwert ist (1.0 + 2.0) + (3.0 + 4.0) = 10.0 durch 4, also 2.5:

```fuga clean value=2x2[2.5;5.0|7.5;10.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (* a (mean a :else 0.0)))
```

Zwei Raster rechnen Texel für Texel an derselben Stelle, auch mit einem Vergleich und mit `not`:

```fuga clean value=2x2[2.0;4.0|6.0;8.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (+ a a))
```

```fuga clean value=2x2[true;true|false;false] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (not (< 2.5 a)))
```

Mit Werten auf der GPU allein ist das Ergebnis wieder einer:

```fuga clean value=gpu[3.5] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (+ (mean a :else 0.0) 1.0))
```

## Modell

```python
def lifted(head, count, apply):
    """A texel operator that takes rasters as well (over_texels)."""
    return count, lambda *args: over_texels(args, lambda values: apply(*values), head)


for head, (count, apply) in list(OPERATORS.items()):
    OPERATORS[head] = lifted(head, count, apply)
```
