---
type: rule
id: LETTER-10
title: "Eine neue Zeile"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-10 Eine neue Zeile

> Ein Zeilenwechsel (U+000A) in `s` beginnt eine neue Zeile.

Satz N10 zu P3 ([[ADR-0161]]). Zwei Zeilen, die Mitte des Ganzen im Nullpunkt; eine leere Zeile zählt wie jede andere:

```fuga clean value=Satz[1.0|a@-0.5/0.0|b@-0.5/-1.0]
(layout "a\nb" :size 1.0)
```

```fuga clean value=Satz[1.0|a@-0.5/0.5|b@-0.5/-1.5]
(layout "a\n\nb" :size 1.0)
```

```fuga clean value=Satz[1.0|a@-0.5/0.0]
(layout "a\n" :size 1.0)
```

```pycon
>>> picture(r'(text "a\nb" :size 1.0)', 4, 2)
'4x2[0.0;0.5;0.5;0.0|0.0;0.5;0.5;0.0]'
```

## Modell

```python
def paragraphs(s, node):
    """The parts of a text between its line feeds, each as its signs with their levels (LETTER-25)."""
    return [with_levels(clusters(part, node), node) for part in without_controls(s).split('\n')]
```
