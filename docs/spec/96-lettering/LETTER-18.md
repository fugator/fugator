---
type: rule
id: LETTER-18
title: "Oben, in der Mitte, unten"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-18 Oben, in der Mitte, unten

> Mit `:anchor :middle` liegt die Mitte zwischen dem oberen Rand der ersten und dem unteren der letzten Zeile bei y = 0, mit `:top` jener obere Rand, mit `:bottom` jener untere; ohne Angabe gilt `:middle`.

Satz N18 zu P4 ([[ADR-0161]]). Untertitel stehen mit `:bottom` fest auf ihrer Unterkante, auch mit zwei Zeilen:

```fuga clean value=Satz[1.0|a@-0.5/1.0|b@-0.5/0.0]
(layout "a\nb" :size 1.0 :anchor :bottom)
```

```fuga clean value=Satz[1.0|a@-0.5/-1.0|b@-0.5/-2.0]
(layout "a\nb" :size 1.0 :anchor :top)
```

```fuga clean value=Satz[1.0|a@-0.5/0.0|b@-0.5/-1.0]
(layout "a\nb" :size 1.0 :anchor :middle)
```

```pycon
>>> picture('(text "ab" :size 1.0 :anchor :top)', 4, 2), picture('(text "ab" :size 1.0 :anchor :bottom)', 4, 2)
('4x2[0.0;0.0;0.0;0.0|0.0;1.0;1.0;0.0]', '4x2[0.0;1.0;1.0;0.0|0.0;0.0;0.0;0.0]')
```

## Modell

```python
def top_edge(height, anchor):
    """Where the first line of a text of this height has its top edge, exactly."""
    return {':middle': height // 2, ':top': 0, ':bottom': height}[anchor]
```
