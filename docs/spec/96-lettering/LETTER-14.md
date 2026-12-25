---
type: rule
id: LETTER-14
title: "Leerraum hinter dem Umbruch"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-14 Leerraum hinter dem Umbruch

> Leerraum hinter der Stelle, an der eine Zeile so endet, gehört noch zu ihr.

Satz N14 zu P3 ([[ADR-0161]]). `a` und `b`, nicht `a`, ein Leerzeichen und `b`:

```fuga clean value=Satz[1.0|a@-0.5/0.0|b@-0.5/-1.0]
(layout "a b" :size 1.0 :width 0.0)
```

So viel es ist, auch am Ende des Textes; dort entsteht keine leere Zeile:

```fuga clean value=Satz[1.0|a@-0.5/0.0|b@-0.5/-1.0]
(layout "a   b  " :size 1.0 :width 1.0)
```

```fuga clean value=Satz[1.0|a@-0.5/-0.5]
(layout "a  " :size 1.0 :width 0.5)
```

## Modell

```python
def with_space_behind(signs, end):
    while end < len(signs) and signs[end][0] in SPACE:
        end += 1
    return end
```
