---
type: rule
id: LETTER-13
title: "Ein Wort, das zu lang ist"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-13 Ein Wort, das zu lang ist

> Passt sie bis zu keiner Lücke, endet sie vor dem ersten Zeichen, das nicht mehr passt, frühestens hinter ihrem ersten.

Satz N13 zu P3 ([[ADR-0161]]). Sonst ragte es in das nächste hinein:

```fuga clean value=Satz[1.0|a@-1.0/0.5|b@0.0/0.5|c@-1.0/-0.5|d@0.0/-0.5|e@-1.0/-1.5|f@0.0/-1.5]
(layout "abcd ef" :size 1.0 :width 2.0)
```

```pycon
>>> picture('(text "abcd" :size 1.0 :width 2.0)', 4, 2)
'4x2[0.0;1.0;1.0;0.0|0.0;1.0;1.0;0.0]'
```

Zwei Leerzeichen am Anfang gehören zur ersten Zeile und zählen zu ihrer Breite:

```pycon
>>> picture('(text "  abc" :size 1.0 :width 3.0)', 4, 2)
'4x2[0.0;0.0;0.5;0.5|0.0;1.0;1.0;0.0]'
```

Auch wo kein Zeichen passt, steht in jeder Zeile eines:

```fuga clean value=Satz[1.0|a@-0.5/0.0|b@-0.5/-1.0]
(layout "ab" :size 1.0 :width 0.0)
```

```fuga clean value=Satz[1.0|a@-0.5/0.0|b@-0.5/-1.0]
(layout "ab" :size 1.0 :width -1.0)
```

## Modell

```python
def forced_end(signs, fits):
    """Where a line without a gap that fits ends: before the first sign that does not fit, behind the first at the earliest."""
    return next(k for k in range(1, len(signs) + 1) if k == len(signs) or not fits(signs[:k + 1]))
```
