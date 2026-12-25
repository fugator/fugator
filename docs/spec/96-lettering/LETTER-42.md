---
type: rule
id: LETTER-42
title: "Durchscheinend"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-42 Durchscheinend

> `:opacity x` an `text` nimmt die Farbe mal `x`.

Satz N42 zu Karte K1 ([[ADR-0161]]), wie `(* 0.5 (text s))` ([[LIB-31]]):

```pycon
>>> picture('(text "a" :size 2.0 :opacity 0.5)', 4, 2)
'4x2[0.0;0.5;0.5;0.0|0.0;0.5;0.5;0.0]'
>>> picture('(text "a" :size 2.0 :opacity 0.5 :color (fn [e] (rgb 0.5 0.0 0.0)))', 4, 2, 'r')
'4x2[0.0;0.25;0.25;0.0|0.0;0.25;0.25;0.0]'
```

```fuga finding=E-TYP-09@1,E-AUFRUF-01@2 size=4x2
(let [a (text "a" :opacity true)
      b (draw-text (layout "a") :opacity 0.5)]
  1)
```

## Modell

```python
def faded(color, x):
    return Color(tuple(f_mul(c, x) for c in color.channels))
```
