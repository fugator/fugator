---
type: rule
id: LINE-20
title: "Ausblenden ohne Ende"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-TIMELINE-01
---
# LINE-20 Ausblenden ohne Ende

> `:fade-out` an einem `Clip` ohne Ende ist `E-TIMELINE-01`.

Aus T14 des Pakets ([[ADR-0145]], P14). Ohne Ende ist der letzte seiner Spur, wenn an ihm kein `:until` steht ([[LINE-15]]):

```fuga finding=E-TIMELINE-01@4
(Video a :file "a.mp4")
(Timeline stueck (Track v
  (Clip a 0:01 :fade-out 1.0)
  (Clip a 0:10 :fade-out 1.0)))
1
```

```fuga clean value=1
(Video a :file "a.mp4")
(Timeline stueck (Track v (Clip a 0:10 :until 0:20 :fade-out 1.0)))
1
```

## Modell

```python
def endless(clips):
    """The last Clip of a track, where it is to fade out and has no end."""
    return [('LINE-20', c.node.line, f'{text_of(c.node)} hat kein Ende, vor dem es ausblenden könnte; schreib :until') for c in clips[-1:]
            if ':fade-out' in c.options and ':until' not in c.options]


@rule('LINE-20')
def fades_without_an_end(facts):
    return said_of(facts, 'LINE-20')
```
