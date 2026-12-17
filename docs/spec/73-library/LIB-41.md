---
type: rule
id: LIB-41
title: "`rgb`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-41 `rgb`

> `(rgb r g b)` ist die Farbe mit den Kanälen r, g, b und a = 1.

Satz N41 zu P13 ([[ADR-0088]]). Werte außerhalb von 0 bis 1 sind erlaubt; eine lineare Farbe für Licht darf heller als 1 sein.

```fuga clean value=1.0
(let [c (rgb 1 1 1)] c.a)
```

```fuga clean value=2.0
(let [c (rgb 2.0 0.0 0.0)] c.r)
```

```fuga finding=E-AUFRUF-01@1
(rgb 1.0 0.0 0.0 1.0)
```

`rgba` nimmt vier `Float`:

```fuga finding=E-AUFRUF-01@1
(rgba 1.0 0.0 0.0 1.0 1.0)
```

```fuga finding=E-TYP-09@1
(rgba true 0.0 0.0 1.0)
```

Beide geben eine `Color`:

```fuga finding=E-TYP-09@1
(not (rgba 1.0 0.0 0.0 1.0))
```

## Modell

```python
library_calls('rgb')


@typer('rgb')
def type_rgb(node, t):
    args = library_types('rgb', node, t, 3, 3)
    for a in args or ():
        t.expect(FLOAT, a, node.line, 'rgb')
    return COLOR if args is not None else ANY


@form('rgb')
def eval_rgb(node, env, run):
    return Color(tuple(library_values('rgb', node, env, run)) + (1.0,))
```
