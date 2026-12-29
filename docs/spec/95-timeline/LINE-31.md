---
type: rule
id: LINE-31
title: "So groß wie der Ausgang"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`eval_texture_of` in [[LINE-17]], `picture_of` in [[87-files]]"
---
# LINE-31 So groß wie der Ausgang

> Das Raster aus `(texture t.s k)` hat die Bezugsgröße der Island; das `:size` einer Quelle zählt dort nicht.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2). Bilder verschiedener Größe ließen sich nicht übereinanderlegen, und wer die eigene Größe eines Films braucht, liest ihn mit `(texture film t)` ([[FILE-27]]). Wie ein Bild in die Fläche passt, sagt weiter sein `:fit` ([[FILE-28]]).

```fuga clean value=[3x2|3x2] size=3x2
(Video film :file "wal.mp4" :size :original)
(Timeline stueck (Track v (Clip film 0:01 :until 0:02)))
[(size-of (texture stueck.v (seconds 1.0))) (size-of (texture stueck.v (seconds 5.0)))]
;; @ 0 film (Video :fps 25 :duration 4.0 :size 4 1)
```

Mit `:fit :contain` steht ein Film von vier Pixeln Breite und einem Pixel Höhe so breit wie die Fläche darin:

```pycon
>>> pictures('''(Video film :file "wal.mp4" :size :original :fit :contain)
... (Timeline stueck (Track v (Clip film 0:00)))
... (texture stueck.v (seconds 1.0))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 4 1)''', 1, (4, 3))
[[None, None, None, None, 25.0, 25.0, 25.0, 25.0, None, None, None, None]]
```

## Modell

```python
AT_THE_ISLAND.append(lambda facts: [n for n in facts.notes.get('timeline-reads', []) if n.items[0].text == 'texture' and tracks_named(n, facts)])      # MEDIA-07
```
