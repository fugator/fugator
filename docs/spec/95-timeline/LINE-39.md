---
type: rule
id: LINE-39
title: "Eine Blende unter null"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-TIMELINE-01
---
# LINE-39 Eine Blende unter null

> Eine Blende von weniger als null Sekunden ist `E-TIMELINE-01`.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 3). Sie gäbe es nicht, und nach [[LINE-15]] endete der `Clip` davor, bevor sie beginnt:

```fuga finding=E-TIMELINE-01@4,E-TIMELINE-01@5
(Video a :file "a.mp4")
(Timeline stueck (Track v
  (Clip a 0:00)
  (Clip a 0:10 :fade-in -2.0)
  (Clip a 0:20 :until 0:30 :fade-out -0.5)))
1
```

Null Sekunden sind erlaubt und keine Blende ([[LINE-19]]):

```fuga clean value=1
(Video a :file "a.mp4")
(Timeline stueck (Track v (Clip a 0:00 :until 0:10 :fade-in 0 :fade-out 0.0)))
1
```

## Modell

```python
def fades_below_zero(clips):
    return [('LINE-39', c.node.line, f'{word} {c.options[word].text}: eine Blende dauert null Sekunden oder länger') for c in clips
            for word in (':fade-in', ':fade-out') if c.time(word) is not None and c.time(word) < 0]


@rule('LINE-39')
def fades_that_go_back(facts):
    return said_of(facts, 'LINE-39')
```
