---
type: rule
id: DRAW-30
title: "Slots"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-30 Slots

> Ein Slot ist ein Delegate mit Ebene: je Instanz auf der CPU, je Instanz auf der GPU, je Eckpunkt oder je Pixel; welche, sagt die Signatur des Operators.

Satz N21, aus N14 von [[ADR-0092]] ([[ADR-0094]], P6). Die Signatur eines Zeichen-Operators steht im Modell als Tabelle seiner Slots, mit ihrer Ebene: `cpu` und `gpu` je Instanz, `vertex` je Eckpunkt, `pixel` je Pixel. Die von `draw` nennt [[DRAW-32]], die von `draw-strokes` [[DRAW-59]] und, für `:pose`, [[POSE-23]] ([[ADR-0105]]):

```pycon
>>> SLOTS['draw']
{':vertex': 'vertex', ':fragment': 'pixel'}
>>> sorted(SLOTS['draw-strokes'].items())
[(':color', 'cpu'), (':curve', 'cpu'), (':fragment', 'pixel'), (':grow', 'cpu'), (':id', 'cpu'), (':offset', 'vertex'), (':pose', 'cpu'), (':width', 'cpu')]
```

## Modell

```python
SLOTS = {}                # head of a drawing operator -> {keyword of a slot: its level, 'cpu', 'gpu', 'vertex' or 'pixel'}
```
