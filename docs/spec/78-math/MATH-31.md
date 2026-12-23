---
type: rule
id: MATH-31
title: "`:seed`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-31 `:seed`

> `noise2`, `noise3` und `fbm` nehmen `:seed`, einen `Int`, ohne Angabe 0.

Satz N26 zu P10 ([[ADR-0107]]). Ein anderer Seed gibt ein anderes Rauschen; er geht als erstes Argument in `hash` ([[MATH-33]]).

```fuga clean value=0.75
(noise2 (vec2 0.5 0.5) :seed 1)
```

```fuga clean value=true
(= (noise2 (vec2 0.4 0.8) :seed 0) (noise2 (vec2 0.4 0.8)))
```

```fuga clean value=0.020824432373046875
(noise3 (vec3 0.25 0.5 0.75) :seed 7)
```

```fuga clean value=0.41809046268463135
(fbm (vec2 0.3 0.7) :seed 2)
```

```fuga finding=E-TYP-09@1
(noise2 (vec2 0.5 0.5) :seed 1.5)
```

```fuga finding=E-TYP-09@1
(fbm (vec2 0.5 0.5) :seed 1.5)
```

## Modell

```python
def seed_type(head, options, node, t):
    if ':seed' in options:
        t.expect(INT, options[':seed'], node.line, f':seed von {head}')


def seed_of(options):
    return options.get(':seed', 0)
```
