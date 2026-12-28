---
type: rule
id: GPU-91
title: "Welche Schritte der Deckung zählen"
status: proposed
decisions:
  - "[[ADR-0184]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, rechnet es nicht."
---
# GPU-91 Welche Schritte der Deckung zählen

> Dabei zählt die Abweichung jedes Schritts in der Folge, in der das Zeichnen nach [[ADR-0094]] rechnet; was ein Treiber umordnet oder zusammenfasst, zählt nicht dazu.

Satz 4 ([[ADR-0184]]), wie [[GPU-76]] für den Vergleich im GPU-Körper: Ein umgeordneter Schritt kann beliebig weit neben dem liegen, den [[ADR-0094]] schreibt (P9 und P22), und dann kippte die Deckung nicht nur am Rand. Für die Röhre eines Strichs stehen die Schritte in P22 Nr. 4 und 5, für das Abbilden und Schneiden eines Dreiecks in P9 und P22 Nr. 1, für seine Kanten in [[GPU-92]].

Ein Strich, 1000 Einheiten vom Ursprung, und die Kamera bei ihm. P22 Nr. 4 zieht zuerst das Auge vom Anfang des Stücks ab, und danach sind alle Zahlen klein. Ein Treiber, der die Produkte ausmultipliziert, rechnete mit Zahlen um eine Million, deren letzte Stelle größer ist als das Quadrat der halben Breite; der Strich wäre dann irgendwo dicker, dünner oder fort, und das darf keine GPU:

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec3)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec3 999.0 0.0 0.0) (vec3 999.0 0.0 0.0) (vec3 1001.0 0.0 0.0) (vec3 1001.0 0.0 0.0)]) :width 0.25 :color (rgb 1.0 1.0 1.0))]
...   :camera (camera :eye (vec3 1000.0 0.0 8.0) :target (vec3 1000.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 14.25))''', 4, 4)
'4x4[0.0;0.0;0.0;0.0|0.25;0.25;0.25;0.25|0.25;0.25;0.25;0.25|0.0;0.0;0.0;0.0]'
```
