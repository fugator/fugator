---
type: rule
id: DRAW-62
title: "Die Normale der Kurve"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-62 Die Normale der Kurve

> Die Normale an einem Punkt der zerlegten Kurve ist (−r.y, r.x, 0) mit Länge 1 für die Richtung `r` vom vorigen zum nächsten Punkt, an den Enden die des ersten oder letzten Stücks.

Satz N44a im Wortlaut des Nachtrags vom 20.12.2026, 19:50 UTC ([[ADR-0094]], Karte K7, „B: Mitte im Ursprung, y oben“). Unter der Kamera ohne Angabe ([[CAM-08]]) zeigt sie auf dem Bild links von der Richtung der Kurve: Ein positives `d` schiebt einen Strich, der nach rechts läuft, nach oben, wie unter K7 A der alte Wortlaut (r.y, −r.x, 0) mit y nach unten.

```pycon
>>> punkte = [((0.0, 0.0, 0.0), 1.0, None, 0.0), ((1.0, 0.0, 0.0), 1.0, None, 1.0), ((1.0, 1.0, 0.0), 1.0, None, 2.0)]
>>> [normal_at(punkte, k) for k in range(3)]
[(-0.0, 1.0, 0.0), (-0.7071067690849304, 0.7071067690849304, 0.0), (-1.0, 0.0, 0.0)]
```

Wo vorheriger und nächster Punkt zusammenfallen, hat die Richtung die Länge 0, und die Normale ist (0, 0, 0) ([[DRAW-82]]): Der Punkt rückt nicht.

Mit einer Pose liegt die Normale in der Ebene des Bilds und dreht mit ihm ([[POSE-24]], [[ADR-0105]]).

## Modell

```python
def normal_at(points, k):
    before, after = (k - 1, k + 1) if 0 < k < len(points) - 1 else (0, 1) if k == 0 else (k - 1, k)
    r = v_sub(points[after][0], points[before][0])
    return unit_or_zero((-r[1], r[0], 0.0))
```
