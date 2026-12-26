---
type: rule
id: LINE-34
title: "Der Anteil einer Blende"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-34 Der Anteil einer Blende

> In einer Blende zählt ein Bild oder ein Ton mal den Anteil ihrer Zeit, der beim Einblenden um ist und beim Ausblenden noch fehlt, einmal gerundet wie zwischen zwei `Key`; wo beide laufen, mal beide.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2): Er sagt [[LINE-19]] auf das Bit genau. Ein Clip von zwei Sekunden, der über seine ganze Länge ein- und ausblendet, ist in der Mitte zu einem Viertel da, eine halbe Sekunde vor dem Ende zu 0.75 · 0.25:

```fuga clean value=[Ton[0.25*a@1.0]|Ton[0.1875*a@1.5]]
(Video a :file "a.mp4")
(Video b :file "b.mp4")
(Video c :file "c.mp4")
(Timeline stueck (Track v (Clip a 0:00 :until 0:02 :fade-in 2.0 :fade-out 2.0)))
[(audio stueck.v (seconds 1.0)) (audio stueck.v (seconds 1.5))]
;; @ 0 a (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 b (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 c (Video :fps 10 :duration 60.0 :size 1 1)
```

Eine Farbe rechnet mit ihrer Deckkraft ([[LIB-43]]); ein Drittel des Wegs:

```pycon
>>> blended(Color((1.0, 0.5, 0.0, 1.0)), [share(1, 3)]).channels
(0.3333333432674408, 0.1666666716337204, 0.0, 0.3333333432674408)
>>> blended(1.0, [])
1.0
```

## Modell

```python
def blended(value, shares):
    """A texel or a volume times each of these shares, one after the other."""
    for u in shares:
        value = apply_operator('*', [value, u])
    return value
```
