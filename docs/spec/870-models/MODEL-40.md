---
type: rule
id: MODEL-40
title: "Welche Bilder ankommen"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-40 Welche Bilder ankommen

> In `images` steht jedes Bild, das wenigstens ein Teil zur Grundfarbe hat und das nicht fehlt, einmal, und kein anderes.

Satz N40 ([[ADR-0200]]). Eine Figur bringt oft auch Bilder mit, die Falten oder Glanz beschreiben; kein Teil nennt sie, und sie lägen nur im Speicher. Drei Teile, und die Datei nennt vier Bilder, von denen `haar.png` fehlt:

```pycon
>>> pictures_of(['fell.png', 'auge.png', 'fell.png', 'haar.png', None], ['fell.png', 'falten.png', 'haar.png', 'auge.png'], ['fell.png', 'falten.png', 'auge.png'])
['fell.png', 'auge.png']
```

## Modell

```python
def pictures_of(shown, named, there):
    """The pictures in images; shown: the picture of each part for its colour, or None, named: those the file names, in its
    order, there: those the host can read."""
    return [n for n in named if n in there and n in shown]
```
