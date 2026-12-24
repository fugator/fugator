---
type: rule
id: LETTER-17
title: "Links, in der Mitte, rechts"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-17 Links, in der Mitte, rechts

> Mit `:align :center` liegt die Mitte jeder Zeile bei x = 0, mit `:left` ihr linker Rand, mit `:right` ihr rechter; ohne Angabe gilt `:center`.

Satz N17 zu P4 ([[ADR-0161]]). Es gilt für jede Zeile für sich:

```fuga clean value=Satz[1.0|a@-0.5/0.0|b@-1.0/-1.0|c@0.0/-1.0]
(layout "a\nbc" :size 1.0)
```

```fuga clean value=Satz[1.0|a@0.0/0.0|b@0.0/-1.0|c@1.0/-1.0]
(layout "a\nbc" :size 1.0 :align :left)
```

```fuga clean value=Satz[1.0|a@-1.0/0.0|b@-2.0/-1.0|c@-1.0/-1.0]
(layout "a\nbc" :size 1.0 :align :right)
```

```fuga clean value=true
(= (extent (layout "a\nbc" :align :center)) (extent (layout "a\nbc")))
```

```pycon
>>> [picture(f'(text "a" :size 2.0 :align {word})', 4, 2) for word in (':left', ':right', ':center')]
['4x2[0.0;0.0;1.0;1.0|0.0;0.0;1.0;1.0]', '4x2[1.0;1.0;0.0;0.0|1.0;1.0;0.0;0.0]', '4x2[0.0;1.0;1.0;0.0|0.0;1.0;1.0;0.0]']
```

## Modell

```python
def left_edge(width, align):
    """Where a line of this width begins, exactly."""
    return {':center': -width // 2, ':left': 0, ':right': -width}[align]
```
