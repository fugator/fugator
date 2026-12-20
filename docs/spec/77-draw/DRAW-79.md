---
type: rule
id: DRAW-79
title: "Die Tangenten"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-79 Die Tangenten

> Die Tangente am ersten Eckpunkt zeigt zum zweiten, die am letzten zum vorletzten, und an einem Teilungspunkt zeigt sie für den vorderen Teil vom nächsten zum vorigen Eckpunkt und für den hinteren umgekehrt, jede mit Länge 1.

Satz N65 aus dem Nachtrag vom 19.12.2026, 13:41 UTC ([[ADR-0094]]). So geht die Kurve an einem Teilungspunkt glatt weiter: Beide Griffe dort liegen auf einer Geraden durch den Anker. Im Beispiel aus [[DRAW-78]] liegen die Griffe am Teilungspunkt (1, 1) waagrecht, parallel zur Richtung von (0, 0) nach (2, 0): etwa (0.5286, 1.0) und (1.9428, 1.0); die am Anfang und am Ende zeigen zum Nachbarn, (0.3333, 0.3333) und (3.6667, −0.3333):

```pycon
>>> k = run_ticks(read('(fit-curve [(vec2 0.0 0.0) (vec2 1.0 1.0) (vec2 2.0 0.0) (vec2 3.0 -1.0) (vec2 4.0 0.0)] :tolerance 0.05)'), 1, ())[0][0]
>>> [show_value(v) for v in k.vertices]
['(0.0 0.0)', '(0.3333333432674408 0.3333333432674408)', '(0.5285954475402832 1.0)', '(1.0 1.0)', '(1.9428091049194336 1.0)', '(2.0571908950805664 -1.0)', '(3.0 -1.0)', '(3.471404552459717 -1.0)', '(3.6666667461395264 -0.3333333432674408)', '(4.0 0.0)']
```

Liegen der vorige und der nächste Eckpunkt eines Teilungspunkts an derselben Stelle, hat die Richtung zwischen ihnen keine Länge, und keine Tangente hat Länge 1; das Modell teilt dann durch 0 und ist nicht bestimmt ([[20-expressions]], non-finite):

```fuga clean open=non-finite
(fit-curve [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 1.0 1.0) (vec2 1.0 0.0) (vec2 2.0 0.0)] :tolerance 0.01)
```

## Modell

```python
def toward(v, w):
    """The direction from the place of v to that of w, with length 1."""
    return v_unit(v_sub(place(w), place(v)))
```
