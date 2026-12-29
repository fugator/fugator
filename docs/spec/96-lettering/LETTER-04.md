---
type: rule
id: LETTER-04
title: "Ein Zeichen, das die Schrift nicht hat"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-04 Ein Zeichen, das die Schrift nicht hat

> Hat eine Schrift für ein Zeichen kein Bild, kommt es aus der mitgebrachten, und hat auch die keines, steht dort ihr Bild für ein fehlendes Zeichen, ein leeres Kästchen.

Satz N4 zu P2 ([[ADR-0161]]). Die Probeschrift hat jedes Zeichen; hier steht je Schrift, für welche Zeichen sie ein Bild hat und welcher Art. Eine Zierschrift ohne `ł`:

```pycon
>>> zier, inter = {'a': 'outline'}, {'a': 'outline', 'ł': 'outline'}
>>> [picture_of(sign, zier, inter) for sign in ('a', 'ł', '🐋')]
['its own', 'brought along', 'an empty box']
```

## Modell

```python
def picture_of(sign, font, brought):
    """Whose picture stands for a sign. font, and brought, the one Fugator brings along: sign -> what its picture there is."""
    return 'its own' if usable(font, sign) else 'brought along' if usable(brought, sign) else 'a gap' if sign in WHITE_SPACE else 'an empty box'    # LETTER-68
```
