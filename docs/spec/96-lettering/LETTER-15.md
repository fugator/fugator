---
type: rule
id: LETTER-15
title: "Leerraum am Ende einer Zeile"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-15 Leerraum am Ende einer Zeile

> Leerraum am Ende einer Zeile zählt nicht zu ihrer Breite.

Satz N15 zu P3 ([[ADR-0161]]). Hinter `ab` steht ein Leerzeichen, und die Zeile ist 2 breit; so steht sie in der Mitte:

```pycon
>>> first_value('(extent (layout "ab cd" :size 1.0 :width 2.0))')
'(2.0 2.0)'
```

Ebenso in einer Zeile, die nicht umbricht, und in einer, die nur aus Leerraum besteht; am Anfang zählt er:

```fuga clean value=Satz[1.0|a@-0.5/-0.5]
(layout "a  " :size 1.0)
```

```fuga clean value=0.0
(let [e (extent (layout "   " :size 1.0))] e.x)
```

```fuga clean value=Satz[1.0|a@0.0/-0.5]
(layout " a" :size 1.0)
```

## Modell

```python
def without_end(line):
    """The line without the white space at its end."""
    end = len(line)
    while end and line[end - 1][0] in SPACE:
        end -= 1
    return line[:end]


def wide(line, size, digits):
    """The width of a line, exactly."""
    return sum(advance(sign, size, digits) for sign, level in without_end(line))
```
