---
type: rule
id: FILE-07
title: "Der Ton zu einer Zeit"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-07 Der Ton zu einer Zeit

> `(audio q t)` ist der Ton des Films oder Tons `q` ab der Stelle `t`.

Satz N7 zu F1, Karte 1 ([[ADR-0133]]). Bild und Ton bekommen dieselbe Zeit und laufen damit gleich.

```fuga clean value=() effects=Ton[film@1.0]->boxen
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(output boxen (audio film (seconds 1.0)))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 0 gong (Sound :duration 1.5)
```

Eine Island im Sample-Takt bekommt das Sample an der Stelle `t`; bei 48000 Hz ist es nach einer Sekunde das Sample 48000. Liegt die Stelle zwischen zwei Samples, ist es das frühere.

```pycon
>>> film = medium('Video')(read('(Video :fps 25 :duration 4.0 :size 2 1)')[0])
>>> sample_at(film, SECOND, False, 48000), sample_at(film, SECOND // 60, False, 48000), sample_at(film, SECOND * 9 // 480000, False, 48000)
(48000, 800, 0)
>>> sample_at(film, 9 * SECOND, False, 48000), sample_at(film, 9 * SECOND, True, 48000)
(None, 48000)
```

## Modell

```python
def sample_at(content, t, loop, rate):
    """The number of the sample of a film or a sound at the time t since its beginning; None where it is silent (FILE-13)."""
    place = place_in(content, t, loop)
    return None if place is None else place * rate // SECOND
```
