---
type: rule
id: LINE-25
title: "Kreise, die gehen"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-TIMELINE-01
---
# LINE-25 Kreise, die gehen

> Jeder `Loop` endet nach seinem Anfang, und zwei `Loop` einer `Timeline` überlappen nicht; sonst ist es `E-TIMELINE-01`.

T19 des Pakets ([[ADR-0145]], Karte 5).

```fuga finding=E-TIMELINE-01@3,E-TIMELINE-01@5,E-TIMELINE-01@6
(Timeline stueck
  (Loop 0:00 0:20)
  (Loop 0:10 0:30)
  (Loop 1:00 2:00)
  (Loop 1:10 1:20)
  (Loop 4:30 4:30))
1
```

Einer darf beginnen, wo der andere endet, und im Text stehen sie, wie sie wollen:

```fuga clean value=1
(Timeline stueck (Loop 0:20 0:30) (Loop 0:00 0:20) (Marker mitte 0:10))
1
```

## Modell

```python
def loop_faults(loops):
    """The Loops that end where they begin or before, and those that overlap one before them in the text."""
    spans = [(p, *map(time_on, p.args)) for p in loops if None not in map(time_on, p.args)]
    out = []
    for k, (p, begins, ends) in enumerate(spans):
        if ends <= begins:
            out.append(('LINE-25', p.node.line, f'{text_of(p.node)} endet nicht nach seinem Anfang'))
        elif any(b < ends and begins < e for q, b, e in spans[:k]):
            out.append(('LINE-25', p.node.line, f'{text_of(p.node)} überlappt einen anderen Loop'))
    return out


@rule('LINE-25')
def loops_that_cannot_be(facts):
    return said_of(facts, 'LINE-25')
```
