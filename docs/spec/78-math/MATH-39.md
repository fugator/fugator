---
type: rule
id: MATH-39
title: "`:octaves`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-39 `:octaves`

> `:octaves` ist ein `Int`, ohne Angabe 5, und gibt n; eines unter 1 zählt als 1, eines über 12 als 12.

Satz N34 zu P12 ([[ADR-0107]]). So hat `fbm` auch in einem GPU-Körper eine feste Grenze ([[GPU-43]]) und bleibt klein ([[MATH-05]]), ohne dass `:octaves` im Text stehen muss. Mit einer Oktave ist `fbm` das Rauschen selbst:

```fuga clean value=true
(= (fbm (vec2 0.3 0.7) :octaves 1) (noise2 (vec2 0.3 0.7)))
```

```fuga clean value=0.08189098536968231
(fbm (vec2 0.3 0.7) :octaves 0)
```

```fuga clean value=true
(= (fbm (vec2 0.3 0.7) :octaves 40) (fbm (vec2 0.3 0.7) :octaves 12))
```

```fuga clean value=0.20248088240623474
(fbm (vec2 0.3 0.7) :octaves 12)
```

```fuga finding=E-TYP-09@1
(fbm (vec2 0.3 0.7) :octaves 2.0)
```

## Modell

```python
def octaves_type(options, node, t):
    if ':octaves' in options:
        t.expect(INT, options[':octaves'], node.line, ':octaves von fbm')


def octave_count(options):
    n = options.get(':octaves', 5)
    one_kind(':octaves', (n,), ('Int',))
    return min(max(n, 1), 12)
```
