---
type: rule
id: FILE-05
title: "Im Kreis"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`frame_at` in [[FILE-01]], `place_in` in [[FILE-13]]"
---
# FILE-05 Im Kreis

> An einem Film oder Ton mit `:loop true` zählt `t` im Kreis.

Satz N5 zu F1 ([[ADR-0133]]). 9 s nach dem Anfang steht ein Film von 4 s bei 1 s, eine Sekunde vor seinem Anfang bei 3 s:

```pycon
>>> pictures('''(Video film :file "wal.mp4" :loop true)
... (texture film (seconds 9.0))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)''', 1)
[25.0]
>>> pictures('''(Video film :file "wal.mp4" :loop true)
... (texture film (seconds -1.0))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)''', 1)
[75.0]
>>> pictures('''(Video film :file "wal.mp4" :loop false)
... (texture film (seconds 9.0))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)''', 1)
[99.0]
```

Ebenso an einem Ton ([[FILE-13]]).
