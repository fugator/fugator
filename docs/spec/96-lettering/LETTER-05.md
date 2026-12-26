---
type: rule
id: LETTER-05
title: "Ein Zeichen mit eigenen Farben"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-05 Ein Zeichen mit eigenen Farben

> Ein Bild mit eigenen Farben zählt dabei wie keines.

Satz N5 ([[ADR-0161]]): Farbige Emoji kommen später. Hat die Datei den Wal auch als Umriss, steht er in der Farbe des Textes da:

```pycon
>>> inter = {'a': 'outline'}
>>> picture_of('🐋', {'🐋': 'colors'}, inter), picture_of('🐋', {'🐋': 'outline'}, inter)
('an empty box', 'its own')
```

## Modell

```python
def usable(font, sign):
    """Has the font a picture of the sign that takes the colour of the text?"""
    return font.get(sign) == 'outline'
```
