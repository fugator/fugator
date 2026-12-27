---
type: rule
id: FILE-01
title: "Das Bild zu einer Zeit"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-01 Das Bild zu einer Zeit

> `(texture v t)` ist das Bild des Films `v`, das zur Zeit `t` ab seinem Anfang steht, mit `t` als `Duration`.

Satz N1 zu F1 ([[ADR-0133]]). Antwort A der Karte 1, „Das Programm, mit einer Zeit“: Ein Film steht, wo das Programm es sagt. Dieser hat 25 Bilder je Sekunde, `t` ist die Zeit des Ticks:

```pycon
>>> pictures('''(Video film :file "wal.mp4")
... (let [s (+ (prev s -1.0) 1.0)]
...   (texture film (seconds (/ s 60.0))))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)''', 6)
[0.0, 0.0, 0.0, 1.0, 1.0, 2.0]
```

Pause und Sprung sind Rechnen mit der Zeit. Hier steht der Film zwei Ticks bei 1 s und springt dann auf 3 s:

```pycon
>>> pictures('''(Video film :file "wal.mp4")
... (let [s (+ (prev s -1.0) 1.0)]
...   (texture film (seconds (if (< s 2.0) 1.0 3.0))))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)''', 4)
[25.0, 25.0, 75.0, 75.0]
```

Auch ein Film mit 29,97 Bildern je Sekunde rechnet genau, nicht mit einer gerundeten Dauer je Bild:

```pycon
>>> pictures('''(Video film :file "wal.mp4")
... (texture film (seconds 3600.0))
... ;; @ 0 film (Video :fps 29.97 :duration 7200.0 :size 1 1)''', 1)
[107892.0]
```

Eine Zahl ist keine Zeit:

```fuga finding=E-TYP-09@2 size=1x1
(Video film :file "wal.mp4")
(texture film 1.5)
```

Hinter dem Ende steht das letzte Bild auch dort, wo die Zahl der Bilder je Sekunde nicht ganz ist:

```pycon
>>> frame_at(medium('Video')(read('(Video :fps 29.97 :duration 4.0 :size 1 1)')[0]), 9 * SECOND, False)
119
```

## Modell

```python
def frame_at(film, t, loop):
    """The number of the picture of a film that stands at the time t since its beginning."""
    num, den = film.fps
    last = -(-film.duration * num // (den * SECOND)) - 1
    if loop:
        t %= film.duration                                        # FILE-05
    return min(max(t * num // (den * SECOND), 0), last)           # FILE-03, FILE-04
```
