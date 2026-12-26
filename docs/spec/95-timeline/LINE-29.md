---
type: rule
id: LINE-29
title: "Anders geschrieben"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-TIMELINE-01
---
# LINE-29 Anders geschrieben

> Was in einer `Timeline` anders geschrieben ist, als diese Sätze es sagen, ist `E-TIMELINE-01`.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2). Eine `Timeline` liest nur der Prüfer; ein verschriebenes Wort stünde sonst still in ihr. Ein Teil, den es nicht gibt, eine Angabe, die niemand liest (P13: Eine `Timeline` hat keine Länge), eine Spur ohne Namen, ein `Key` ohne Wert und eine Kurve, die es nicht gibt:

```fuga finding=E-TIMELINE-01@2,E-TIMELINE-01@2,E-TIMELINE-01@3,E-TIMELINE-01@4,E-TIMELINE-01@5,E-TIMELINE-01@6
(Timeline stueck
  :length 5:00
  (Trak wind (Key 0:00 0.0))
  (Track (Key 0:00 0.0))
  (Track wind (Key 0:00))
  (Track licht (Key 0:00 0.0) (Key 0:10 1.0 :ease :bounce)))
1
```

Eine Angabe zweimal, eine ohne Wert, ein Ausdruck statt einer Zeit und eine Quelle, die kein Name ist:

```fuga finding=E-TIMELINE-01@3,E-TIMELINE-01@4,E-TIMELINE-01@5,E-TIMELINE-01@6,E-TIMELINE-01@7,E-TIMELINE-01@8,E-TIMELINE-01@9
(Video film :file "wal.mp4")
(Timeline stueck
  (Track a (Clip film 0:00 :from 1.0 :from 2.0))
  (Track b (Clip film 0:00 :until))
  (Track c (Clip film (seconds 1.0)))
  (Track d (Clip "wal.mp4" 0:00))
  (Track e (Clip film 0:00 :volume 0.5))
  (Loop 0:10)
  (Marker sturm))
1
```

So ist es geschrieben, wie die Sätze es sagen; die Angaben stehen, wie sie wollen:

```fuga clean value=1
(Video film :file "wal.mp4")
(Timeline stueck
  (Loop 0:10 0:20)
  (Track licht (Key 0:00 0.0) (Key 0:10 1.0 :ease :in-out))
  (Track b (Clip film 0:00 :fade-out 0.5 :from 1.0 :until 0:30))
  (Marker sturm 0:12))
1
```

Ein Loch ist kein Fehler ([[HOLE-02]]); wer einen Teil noch schreibt, bekommt nur gemeldet, was auch danach falsch wäre. Rechnen kann das Modell ein Programm mit einem Loch in einer Deklaration noch nicht:

```fuga clean open=holes unfinished=3,3,4,4,5,6,7,8
(Image titel :file "titel.png")
(Timeline stueck
  (Track a (Key _ 0.0) (Key 0:01 _))
  (Track _ (Key 0:00 1.0 :ease _))
  (Track b _)
  (Track c (Clip _ 0:00))
  (Track d (Clip titel 0:00 _ 0:10))
  _)
1
```

```fuga finding=E-TIMELINE-01@3,E-TIMELINE-01@4,E-TIMELINE-01@5 open=holes unfinished=3,4,5
(Image titel :file "titel.png")
(Timeline stueck
  (Track a (Key 1h _))
  (Track b (Key 0:02 _) (Key 0:01 1.0))
  (Track c (Key 0:00 1.0) _ (Clip titel 0:00)))
1
```

## Modell

```python
@rule('LINE-29')
def written_otherwise(facts):
    return said_of(facts, 'LINE-29')
```
