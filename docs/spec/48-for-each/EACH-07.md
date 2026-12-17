---
type: rule
id: EACH-07
title: "Mit :wrap true bestimmt die erste Sammlung die Länge"
status: dropped
source: "kern 5.2 Nr. 2 (E2, W4)"
decisions:
  - "[[ADR-0052]]"
---
# EACH-07 Mit `:wrap true` bestimmt die erste Sammlung die Länge

> Mit `:wrap true` bestimmt die erste die Länge, alle weiteren werden im Kreis gelesen; ist eine leer, ist das Ergebnis leer.

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[EACH-10]] sagt dasselbe, mit dem Rest des Satzes. Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Der dritte Satz von kern 5.2 Nr. 2 bis zum zweiten Strichpunkt, wörtlich ([[ADR-0052]], Z15); was danach steht, ist [[EACH-08]]. Die erste Sammlung gibt die Zahl der Elemente, die weiteren beginnen von vorn, wenn sie zu Ende sind:

```fuga clean value=[1|2|1|2|1]
(for-each [i (range 5) c [1 2] :wrap true] c)
```

Ist die erste kürzer, bleibt es bei ihrer Länge:

```fuga clean value=[4|6]
(for-each [x [1 2] y [3 4 5] :wrap true] (+ x y))
```

Ist eine Sammlung leer, ist das Ergebnis leer:

```fuga clean value=[]
(for-each [i (range 3) c (list Int) :wrap true] c)
```

## Modell

```python
def wrapped(lists):
    """With :wrap true the first gives the length and the others are read in a circle; one empty, all empty."""
    if not all(lists):
        return []
    return [[l[i % len(l)] for l in lists] for i in range(len(lists[0]))]
```
