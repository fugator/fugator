---
type: rule
id: LINE-06
title: "In der Folge der Zeit"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-TIMELINE-01
---
# LINE-06 In der Folge der Zeit

> Die Zeiten der `Key` und der `Clip` eines `Track` nehmen im Text nicht ab; sonst ist es `E-TIMELINE-01`.

Aus T3 des Pakets ([[ADR-0145]], P11). Der Befund steht an dem, der zu früh kommt:

```fuga finding=E-TIMELINE-01@5,E-TIMELINE-01@6
(Video film :file "wal.mp4")
(Timeline stueck
  (Track wind
    (Key 2:00 1.0)
    (Key 0:20 0.0))
  (Track bild (Clip film 0:10) (Clip film 0:05)))
1
```

Zwei zur selben Zeit dürfen es sein ([[LINE-14]]), und verschiedene Spuren stehen, wie sie wollen:

```fuga clean value=2.0
(Timeline stueck
  (Track wind (Key 2:00 1.0) (Key 2:00 2.0))
  (Track licht (Key 0:00 0.0)))
(track stueck.wind (seconds 120.0))
```

## Modell

```python
def order_faults(pieces):
    """A Key or a Clip that stands behind a later one."""
    timed = [p for p in pieces if at(p) is not None]
    return [('LINE-06', b.node.line, f'{text_of(b.node)} steht hinter {text_of(a.node)} und kommt früher') for a, b in zip(timed, timed[1:]) if at(b) < at(a)]


@rule('LINE-06')
def out_of_order(facts):
    return said_of(facts, 'LINE-06')
```
