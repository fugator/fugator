---
type: rule
id: LETTER-27
title: "Wie groß ein Text ist"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-27 Wie groß ein Text ist

> `(extent l)` ist die `Vec2` aus der Breite der breitesten Zeile und dem Abstand vom oberen Rand der ersten bis zum unteren der letzten.

Satz N27 zu W5 ([[ADR-0161]]). Damit wird ein Kasten so breit wie sein Text:

```pycon
>>> first_value('(extent (layout "ab-cd" :size 1.0 :width 3.0))')
'(3.0 2.0)'
```

```fuga finding=E-TYP-09@1
(extent "abc")
```

```fuga finding=E-AUFRUF-01@1
(extent)
```

## Modell

```python
fixed_call('extent', [LAYOUT], VEC2)


@form('extent')
def eval_extent(node, env, run):
    (l,) = library_values(node, env, run)
    return Vector(l.extent)
```
