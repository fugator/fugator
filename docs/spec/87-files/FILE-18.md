---
type: rule
id: FILE-18
title: "Vor dem ersten Event"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`eval_texture` und `eval_audio` in [[87-files]], `since_event` in [[FILE-17]]"
---
# FILE-18 Vor dem ersten Event

> Vor dem ersten Event ist das Bild durchsichtig und der Ton still.

Satz N18 zu P7 ([[ADR-0133]]). Zu P7. Auch was hinter `:else` steht, gilt dann nicht, denn der Film ist da ([[FILE-24]]):

```pycon
>>> pictures('''(Trigger los)
... (Video film :file "wal.mp4")
... (Image testbild :file "testbild.png")
... (texture film :on (port show los) :else (texture testbild))
... ;; @ 0 testbild (Image :size 1 1)
... ;; @ 2 film (Video :fps 25 :duration 4.0 :size 1 1)
... ;; @ 6 los''', 8)
[1.0, 1.0, None, None, 0.0, 0.0, 0.0, 1.0]
```

Der Ton ist in dieser Zeit still ([[FILE-17]]).
