---
type: rule
id: FILE-25
title: "Ein Ton, der nicht da ist"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`eval_audio` in [[87-files]]"
---
# FILE-25 Ein Ton, der nicht da ist

> Ist ein Ton nicht da oder noch nicht geladen, ist er still.

Satz N25 zu NE1 Punkt 2 ([[ADR-0133]]). Zu NE1 Punkt 2. Fehlt `gong.wav`, bleibt der Knopf stumm, und alles andere läuft:

```fuga clean value=() effects=Ton[film@0.5]->boxen
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(output boxen (+ (audio film (seconds 0.5)) (audio gong)))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
```
