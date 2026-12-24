---
type: rule
id: FILE-04
title: "Das letzte Bild bleibt"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`frame_at` in [[FILE-01]]"
---
# FILE-04 Das letzte Bild bleibt

> Nach dem Ende eines Films ohne `:loop true` gilt sein letztes Bild.

Satz N4 zu F2 ([[ADR-0133]]). Antwort A der Karte 2, „Das letzte Bild“. Der Film ist 4 s lang, sein letztes Bild ist Nummer 99:

```pycon
>>> pictures('''(Video film :file "wal.mp4")
... (let [s (+ (prev s -1.0) 1.0)]
...   (texture film (seconds (+ 3.99 (* 2.505 s)))))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)''', 3)
[99.0, 99.0, 99.0]
```

Endet ein Film mitten in einem Bild, ist dieses das letzte; hier ist es das elfte, das bei 0,40 s beginnt:

```pycon
>>> pictures('''(Video film :file "wal.mp4")
... (texture film (seconds 9.0))
... ;; @ 0 film (Video :fps 25 :duration 0.41 :size 1 1)''', 1)
[10.0]
```

Wer nach dem Ende etwas anderes zeigen will, fragt `ended?` ([[FILE-14]]).
