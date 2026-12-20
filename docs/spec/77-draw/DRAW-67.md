---
type: rule
id: DRAW-67
title: ".normal"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`stroke_value` in [[DRAW-65]] gibt `.normal` als Richtung vom Punkt der Mittellinie zum Punkt, den `centre_point` ([[DRAW-66]]) findet, mit `unit_or_zero` ([[DRAW-82]])."
---
# DRAW-67 `.normal`

> `.normal` ist die Richtung von diesem Punkt der Mittellinie zum ersten Punkt der Röhre auf dem Strahl, mit Länge 1.

Satz N46c im Wortlaut des Nachtrags vom 19.12.2026, 13:41 UTC ([[ADR-0094]], P16). So ist `.normal` die Normale der Oberfläche, wie Licht sie braucht. In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 10. Im Beispiel aus [[DRAW-66]] zeigt sie zur Kamera und ein wenig nach oben, etwa (0, 0.2348, 0.9720):

```pycon
>>> k = Curve(tuple(Vector(p) for p in ((-3.0, 0.0), (-3.0, 0.0), (3.0, 0.0), (3.0, 0.0))))
>>> punkte = stroke_points(k, 1.0, Color((1.0, 1.0, 1.0, 1.0)))
>>> stuecke = [(p[0], q[0], p[1], q[1]) for p, q in zip(punkte, punkte[1:])]
>>> n, q, h = centre_point(stuecke, CANVAS, ray(CANVAS, *middle_of(4, 3, (8, 8)), 1.0))
>>> unit_or_zero(v_sub(h, on_line(punkte[n][0], punkte[n + 1][0], q)))
(-1.490129442061061e-08, 0.2348141074180603, 0.9720402956008911)
```

In einem Programm kommt sie in `f` an; als Farbe in 16 Bit:

```pycon
>>> roehre = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.0 0.0) (vec2 -3.0 0.0) (vec2 3.0 0.0) (vec2 3.0 0.0)]) :width 1.0 :color (rgb 1.0 1.0 1.0))]
...   :fragment (fn [f s] (rgb f.u f.normal.y f.normal.z)))'''
>>> show_value(run_ticks(read(roehre), 1, (8, 8))[0][0].texels[3 * 8 + 4])
'(0.51953125 0.23486328125 0.97216796875 1.0)'
```

Wer Licht will, rechnet es aus `.normal` selbst ([[DRAW-69]]); unter K8 B wäre es eingebaut gewesen.
