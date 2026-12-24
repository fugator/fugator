---
type: rule
id: FILE-39
title: "Aufrecht"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-39 Aufrecht

> Vermerkt eine Datei, wie sie gedreht ist, dreht der Host ihr Bild.

Satz N39 zu P11 ([[ADR-0133]]). Ein Foto, das man mit dem Telefon hochkant gemacht hat, liegt in der Datei quer, mit dem Vermerk, um wie viele Viertel es im Uhrzeigersinn zu drehen ist. `upright` bekommt die Zeilen, wie sie in der Datei stehen:

```pycon
>>> upright(['abc', 'def'], 1), upright(['abc', 'def'], 2), upright(['abc', 'def'], 0)
(['da', 'eb', 'fc'], ['fed', 'cba'], ['abc', 'def'])
```

Seine Größe ist die des gedrehten Bildes; sie gilt mit `:size :original` ([[FILE-27]]).

## Modell

```python
def upright(rows, quarters):
    """The rows of a picture turned clockwise by so many quarters."""
    for _ in range(quarters):
        rows = [''.join(column) for column in zip(*reversed(rows))]
    return rows
```
