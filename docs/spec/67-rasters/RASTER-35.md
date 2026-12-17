---
type: rule
id: RASTER-35
title: "select wählt je Texel"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# RASTER-35 select wählt je Texel

> `(select c a b)` ist je Texel der Texel von `a`, wo `c` wahr ist, sonst der von `b`; beide Seiten werden gerechnet.

Folgerung Z3 ([[ADR-0058]]): je Texel der Texel von `a`, wo die Bedingung wahr ist, sonst der von `b`:

```fuga clean value=2x2[0.0;0.0|3.0;4.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (select (< 2.5 a) a 0.0))
```

```fuga clean value=2x2[1.0;1.0|-1.0;-1.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (select (< a 2.5) 1.0 -1.0))
```

Beide Seiten werden gerechnet, auch wo keiner ihrer Texel genommen wird: Hier hat die zweite Seite verschiedene Größen und scheitert ([[RASTER-24]]), obwohl die Bedingung überall wahr ist:

```fuga clean open=failure size=4x2
(let [k 0.25
      c (generate (rel 0.5) (fn [p] true))]
  (select c (generate (rel 0.5) (fn [p] 1.0)) (+ (generate (rel k) (fn [p] 1.0)) (generate (rel 0.5) (fn [p] 1.0)))))
```

Ohne ein Raster wählt `select` nichts aus; was es dann tut, sagen die Typen:

```fuga clean open=raster-signatures
(select true 1.0 2.0)
```

## Modell

```python
@form('select')
def eval_select(node, env, run):
    c, a, b = [evaluate(x, env, run) for x in node.items[1:]]
    if not any(isinstance(x, Raster) for x in (c, a, b)):
        not_modelled('raster-signatures', f'select in Zeile {node.line} ohne Raster')
    return over_texels((c, a, b), lambda t: texel_value(chosen(t, node), node), 'select')


def chosen(t, node):
    """Both sides of one kind, as an if gives its branches one type (TYPE-04): the checker does not know the type of a
    raster and does not see it (box raster-signatures)."""
    one_kind(f'select in Zeile {node.line}', t[1:], ())
    return t[1] if truth(t[0], f'select in Zeile {node.line}') else t[2]
```
