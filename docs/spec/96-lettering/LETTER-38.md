---
type: rule
id: LETTER-38
title: "Wo sich Zeichen überlappen"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`boxes_part` in [[LETTER-36]] ist ein Teil je Text, und je Probepunkt mischt ein Teil einmal ([[DRAW-42]])"
---
# LETTER-38 Wo sich Zeichen überlappen

> Jeder Probepunkt, den mehrere Zeichen eines Textes decken, mischt einmal.

Satz N38 zu Karte K1 ([[ADR-0161]]), wie bei Strichen mit einem `id` ([[DRAW-58]]). Zwei Zeilen übereinander, jede halb durchsichtig, geben 0.5, nicht 0.75; zwei Texte mischen jeder für sich:

```pycon
>>> picture(r'(text "a\nb" :size 2.0 :line 0.0 :color (rgba 1.0 1.0 1.0 0.5))', 4, 2)
'4x2[0.0;0.5;0.5;0.0|0.0;0.5;0.5;0.0]'
>>> picture('(let [a (layout "a" :size 2.0)] (draw-text [1 2] :text a :color (rgba 1.0 1.0 1.0 0.5)))', 4, 2)
'4x2[0.0;0.75;0.75;0.0|0.0;0.75;0.75;0.0]'
```
