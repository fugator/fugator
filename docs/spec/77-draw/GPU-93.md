---
type: rule
id: GPU-93
title: "Was von der Deckung abhängt"
status: proposed
decisions:
  - "[[ADR-0184]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, rechnet es nicht."
---
# GPU-93 Was von der Deckung abhängt

> Was von der Deckung abhängt, rechnet die GPU mit den Probepunkten, die eine Form bei ihr deckt; dort darf auch ein `Int`, ein `Bool` oder ein Enum von seiner Bedeutung abweichen.

Satz 6 ([[ADR-0184]]), wie [[GPU-78]] für das, was von einem Vergleich abhängt. Ein Texel ist also der Mittelwert der Probepunkte, wie die GPU sie hat ([[DRAW-42]]). Ein Feld aus `Int`, `Bool` oder einem Enum hat einen einzigen Probepunkt, die Mitte des Texels ([[DRAW-44]]). Hier läuft die Kante des Dreiecks durch die Mitte von zwei Texeln, und es deckt sie nicht; eine GPU darf dort 7 statt 0 geben, aber keine andere Zahl. Den zwei übrigen Texeln gibt jede GPU 7 und 0:

```pycon
>>> picture('''(defrecord Lage (farbe Color) (nr Int))
... (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace
...   :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :nr 7)))''', 2, 2)
'2x2[(Lage :farbe (1.0 1.0 1.0 1.0) :nr 7);(Lage :farbe (0.375 0.375 0.375 0.375) :nr 0)|(Lage :farbe (0.375 0.375 0.375 0.375) :nr 0);(Lage :farbe (0.0 0.0 0.0 0.0) :nr 0)]'
```
