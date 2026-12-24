---
type: rule
id: LETTER-12
title: "Umbrechen an einer Lücke"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-12 Umbrechen an einer Lücke

> Mit `:width b` endet eine Zeile, die sonst breiter als `b` wäre, an der letzten Lücke, bis zu der sie passt; eine Lücke ist zwischen einem Zeichen und dem Leerraum dahinter und hinter einem `-`, vor dem ein Zeichen steht, das kein Leerraum ist.

Satz N12 zu P3 ([[ADR-0161]]), am Ende genauer als im Dokument (Nachtrag 1). Die Zeile endet an der letzten Lücke, die passt, nicht an der ersten:

```fuga clean value=Satz[1.0|a@-1.5/0.0|b@0.5/0.0|c@-0.5/-1.0]
(layout "a b c" :size 1.0 :width 4.0)
```

Hinter `-` bricht sie auch ohne Leerraum, und der Strich bleibt oben:

```fuga clean value=Satz[1.0|a@-1.5/0.0|b@-0.5/0.0|-@0.5/0.0|c@-1.0/-1.0|d@0.0/-1.0]
(layout "ab-cd" :size 1.0 :width 3.0)
```

```fuga clean value=Satz[1.0|a@-1.0/0.0|-@0.0/0.0|b@-1.0/-1.0|c@0.0/-1.0]
(layout "a-bc" :size 1.0 :width 3.0)
```

Passt sie nur bis zu einer frühen Lücke, endet sie dort, auch hinter dem ersten Zeichen:

```fuga clean value=Satz[1.0|a@-0.5/0.0|b@-1.5/-1.0|c@-0.5/-1.0|d@0.5/-1.0]
(layout "a bcd" :size 1.0 :width 3.0)
```

Ein Minus vor einer Zahl bleibt bei ihr, denn davor steht Leerraum oder nichts:

```fuga clean value=Satz[1.0|u@-1.0/0.5|m@0.0/0.5|-@-1.0/-0.5|5@0.0/-0.5|-@-1.0/-1.5|3@0.0/-1.5]
(layout "um -5\n-3" :size 1.0 :width 4.0)
```

Eine Zeile, die genau passt, bricht nicht, und ohne `:width` bricht keine:

```fuga clean value=Satz[1.0|a@-1.5/-0.5|b@0.5/-0.5]
(layout "a b" :size 1.0 :width 3.0)
```

```pycon
>>> picture('(text "ab cd" :size 1.0 :width 2.0)', 4, 2)
'4x2[0.0;1.0;1.0;0.0|0.0;1.0;1.0;0.0]'
>>> picture('(text "ab-cd" :size 1.0 :width 3.0)', 4, 2)
'4x2[0.5;1.0;1.0;0.5|0.0;1.0;1.0;0.0]'
>>> picture('(text "ab cd" :size 1.0)', 4, 2)
'4x2[0.5;0.25;0.25;0.5|0.5;0.25;0.25;0.5]'
```

Zwischen zwei Leerzeichen liegt keine Lücke. Jede Zeile eines Textes mit mehreren bricht für sich:

```fuga clean value=Satz[1.0|a@-0.5/1.0|b@-0.5/0.0|c@-0.5/-1.0|d@-0.5/-2.0]
(layout "a b\nc d" :size 1.0 :width 1.0)
```

## Modell

```python
def broken(signs, fits):
    """The lines a part of the text without a line feed makes; fits says whether a line of these signs fits into :width."""
    lines = []
    while signs and not fits(signs):
        gaps = [k for k in range(1, len(signs)) if is_gap(signs, k) and fits(signs[:k])]
        end = with_space_behind(signs, gaps[-1] if gaps else forced_end(signs, fits))
        lines.append(signs[:end])
        signs = signs[end:]
    return lines + [signs] if signs or not lines else lines


def is_gap(signs, k):
    """Is there a gap before the k-th sign?"""
    earlier, before, behind = signs[k - 2][0] if k > 1 else ' ', signs[k - 1][0], signs[k][0]
    return behind in SPACE and before not in SPACE or before == '-' and earlier not in SPACE
```
