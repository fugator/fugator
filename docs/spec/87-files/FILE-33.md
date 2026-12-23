---
type: rule
id: FILE-33
title: "Die Folge der Bilder"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-33 Die Folge der Bilder

> Die Bilder stehen in der Folge ihrer Dateinamen, ohne Rücksicht auf Groß und Klein, mit Ziffern hintereinander als einer Zahl und bei Gleichstand nach ihren Codepunkten.

Satz N33 zu P10 ([[ADR-0133]]). Wie ein Mensch sie zählt: `bild2` vor `bild10`. „Bild1“ und „bild01“ sind ohne Groß und Klein und als Zahl gleich, und „B“ hat den kleineren Codepunkt.

```pycon
>>> sorted(['bild10.jpg', 'bild2.jpg', 'bild01.jpg', 'Bild1.jpg'], key=in_order)
['Bild1.jpg', 'bild01.jpg', 'bild2.jpg', 'bild10.jpg']
>>> sorted(['b.jpg', '10.jpg', 'A.jpg', '9b.jpg', '(1).jpg', '9.jpg', 'a2b3.jpg', 'a2b.jpg'], key=in_order)
['(1).jpg', '9.jpg', '9b.jpg', '10.jpg', 'A.jpg', 'a2b.jpg', 'a2b3.jpg', 'b.jpg']
```

Eine Zahl steht unter den anderen Zeichen, wo ihre erste Ziffer stünde. Im Drehbuch ist das Bild in der k-ten Datei, von 0 an, ein Grau vom Wert k:

```pycon
>>> pictures('''(Images bilder :folder "fotos/" :watch true)
... (let [n (+ (prev n -1) 1)] (texture bilder n))
... ;; @ 0 bilder (Images :size 1 1 :names "bild10.jpg" "bild2.jpg" "Bild1.jpg")''', 3)
[2.0, 1.0, 0.0]
```

## Modell

```python
def in_order(name):
    """What the names of files are compared by: their characters in lower case, digits in a row as one number in the
    place of the digit 0; then their code points."""
    parts, digits = [], ''
    for c in name.lower() + ' ':
        if c in '0123456789':
            digits += c
            continue
        if digits:
            parts.append((ord('0'), int(digits)))
        parts.append((ord(c), 0))
        digits = ''
    return parts, name
```
