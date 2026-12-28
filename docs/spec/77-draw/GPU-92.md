---
type: rule
id: GPU-92
title: "Die Schritte an der Kante eines Dreiecks"
status: proposed
decisions:
  - "[[ADR-0184]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, rechnet es nicht."
---
# GPU-92 Die Schritte an der Kante eines Dreiecks

> Für die Kante eines Dreiecks zählt sie, als rechnete das Zeichnen im Raum des Ziels (b.x − a.x) · (p.y − a.y) − (b.y − a.y) · (p.x − a.x) in `Float`, mit dem Probepunkt p und den Enden a und b der Kante, a weiter links als b und bei gleichem x weiter oben.

Satz 5 ([[ADR-0184]]). Die Bedeutung rechnet die Kanten eines Dreiecks genau, aus den Ecken im Raum des Ziels, wie binary32 sie gibt ([[DRAW-41]]); eine GPU rechnet in `Float`, und irgendeine Folge muss sagen, wie weit sie danebenliegen darf. Die Zahl hat auf der einen Seite der Kante ein Plus und auf der anderen ein Minus. Rechnet eine Engine genauer, etwa vom näheren Ende aus, darf sie das. Die Abweichung wird größer, je weiter die Ecken weg liegen.

Zwei Dreiecke, deren schräge Kante fast auf derselben Geraden liegt, ein Zehntausendstel neben Probepunkten. In der Bedeutung geben beide dasselbe Bild. Beim ersten sind die Zahlen etwa 1, ein Schritt weicht um etwa ein Zehnmillionstel ab, und keine GPU darf einen dieser Punkte anders sehen. Beim zweiten liegen die Ecken 500 weit weg; dort kann die Abweichung größer sein als der Abstand, und eine GPU darf die Punkte an der Kante anders sehen:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec2 -0.7499 -1.0) (vec2 1.2501 1.0) (vec2 -9.0 1.0)]) {weiss})', 2, 2)
'2x2[1.0;0.8125|0.8125;0.0625]'
>>> picture(f'(draw (mesh [(vec2 -499.7499 -500.0) (vec2 500.2501 500.0) (vec2 -999.0 500.0)]) {weiss})', 2, 2)
'2x2[1.0;0.8125|0.8125;0.0625]'
```
