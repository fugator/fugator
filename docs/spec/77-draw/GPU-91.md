---
type: rule
id: GPU-91
title: "Welche Schritte der Deckung zählen"
status: proposed
decisions:
  - "[[ADR-0181]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, rechnet es nicht."
---
# GPU-91 Welche Schritte der Deckung zählen

> Dabei zählt die Abweichung jedes Schritts in der Folge, in der das Zeichnen nach [[ADR-0094]] rechnet, auch bei den Kanten eines Dreiecks, die in der Bedeutung genau gerechnet sind; was ein Treiber umordnet oder zusammenfasst, zählt nicht dazu.

Satz 4 ([[ADR-0181]]), wie [[GPU-76]] für den Vergleich im GPU-Körper: Ein umgeordneter Schritt kann beliebig weit neben dem liegen, den [[ADR-0094]] schreibt (P9 und P22), und dann kippte die Deckung nicht nur an der Kante. Die Kanten eines Dreiecks rechnet die Bedeutung genau, aus den Ecken, wie binary32 sie gibt ([[DRAW-41]]); eine GPU rechnet sie in `Float`, und ihre Schritte weichen umso weiter ab, je größer die Zahlen darin sind.

Zwei Dreiecke, deren schräge Kante auf derselben Geraden liegt, ein Zehntausendstel neben Probepunkten. In der Bedeutung geben beide dasselbe Bild. Beim ersten sind die Zahlen etwa 1, ein Schritt weicht um etwa ein Zehnmillionstel ab, und keine GPU darf einen dieser Punkte anders sehen. Beim zweiten liegen die Ecken 500 weit weg; dort kann die Abweichung größer sein als der Abstand, und eine GPU darf die Punkte an der Kante anders sehen:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec2 -0.7499 -1.0) (vec2 1.2501 1.0) (vec2 -9.0 1.0)]) {weiss})', 2, 2)
'2x2[1.0;0.8125|0.8125;0.0625]'
>>> picture(f'(draw (mesh [(vec2 -499.7499 -500.0) (vec2 500.2501 500.0) (vec2 -999.0 500.0)]) {weiss})', 2, 2)
'2x2[1.0;0.8125|0.8125;0.0625]'
```
