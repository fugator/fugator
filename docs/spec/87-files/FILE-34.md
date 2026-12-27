---
type: rule
id: FILE-34
title: "Ein Bild nach seinem Platz"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-34 Ein Bild nach seinem Platz

> `(texture bs i)` ist mit einem `Int` das Bild am Platz `i`, von 0 an und im Kreis gezählt.

Satz N34 zu P10 ([[ADR-0133]]). Damit läuft eine Diashow ohne `mod` und ohne Sonderfall weiter, wenn ein Foto dazukommt. Bei drei Bildern sind Platz 3 und −3 das erste:

```pycon
>>> pictures('''(Images bilder :folder "fotos/" :watch true)
... (let [n (+ (prev n -5) 1)] (texture bilder n))
... ;; @ 0 bilder (Images :size 1 1 :names "a.jpg" "b.jpg" "c.jpg")''', 9)
[2.0, 0.0, 1.0, 2.0, 0.0, 1.0, 2.0, 0.0, 1.0]
```

```fuga finding=E-TYP-09@2 size=1x1
(Images bilder :folder "fotos/" :watch true)
(texture bilder 1.5)
```

## Modell

```python
def picture_in(folder, which):
    """The number of the picture at a place, counted from 0 in a circle, or of the name; None where there is none."""
    found = pictures_in(folder)
    if isinstance(which, str):
        return dict(found).get(which)                             # FILE-35
    return found[which % len(found)][1] if found else None        # FILE-36
```
