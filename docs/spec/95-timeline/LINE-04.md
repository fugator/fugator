---
type: rule
id: LINE-04
title: "Keine Zeit"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-TIMELINE-01
---
# LINE-04 Keine Zeit

> Ein Blatt an der Stelle einer Zeit in einer `Timeline`, das weder `m:ss` noch `h:mm:ss` noch eine Zahl ist, ist `E-TIMELINE-01`.

Aus T2 des Pakets ([[ADR-0145]], Karte 7). `1:75` gibt es nicht, `0:5` ist nicht so geschrieben, ein Timecode mit Bildern steht hier nicht, und ein Name ist keine Zeit:

```fuga finding=E-TIMELINE-01@3,E-TIMELINE-01@4,E-TIMELINE-01@5,E-TIMELINE-01@6,E-TIMELINE-01@7,E-TIMELINE-01@8
(Timeline stueck
  (Track wind
    (Key 1:75 0.0)
    (Key 0:5 0.0)
    (Key 00:00:10:00 0.0))
  (Loop 0:00 ende)
  (Marker a 1:60:00)
  (Marker b 0:10.))
1
```

Richtig geschrieben:

```fuga clean value=0.0
(Timeline stueck
  (Track wind (Key 1:15 0.0) (Key 75.5 0.0))
  (Loop 0:00 0:05)
  (Marker b 0:10.25))
(track stueck.wind (seconds 0.0))
```

Ebenso hinter einem Wort eines `Clip`:

```fuga finding=E-TIMELINE-01@4,E-TIMELINE-01@5
(Video film :file "wal.mp4")
(Timeline stueck
  (Track bild (Clip film 0:00
    :until "0:30"
    :fade-in true)))
1
```

## Modell

```python
@rule('LINE-04')
def no_time(facts):
    return said_of(facts, 'LINE-04')
```
