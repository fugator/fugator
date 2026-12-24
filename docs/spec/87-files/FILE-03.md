---
type: rule
id: FILE-03
title: "Vor dem Anfang"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`frame_at` in [[FILE-01]]"
---
# FILE-03 Vor dem Anfang

> Vor dem Anfang eines Films ohne `:loop true` gilt sein erstes Bild.

Satz N3 zu F1 ([[ADR-0133]]).

```pycon
>>> pictures('''(Video film :file "wal.mp4")
... (texture film (seconds -2.0))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)''', 1)
[0.0]
```
