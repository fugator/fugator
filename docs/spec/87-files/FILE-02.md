---
type: rule
id: FILE-02
title: "Ohne Zeit läuft ein Film mit der Show"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`time_read` in [[87-files]]"
---
# FILE-02 Ohne Zeit läuft ein Film mit der Show

> Ohne `t` gilt die Zeit, die `now` seit dem Beginn der Show zählt.

Satz N2 zu F1 ([[ADR-0133]]). Zu Karte 1: Ohne Zeit läuft er einfach, wie in [[SZ-08]]. In Tick 60 ist die Show 1 s alt:

```pycon
>>> pictures('''(Video film :file "wal.mp4")
... (texture film)
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)''', 61)[::60]
[0.0, 25.0]
```

Auch ein Ton und die Frage nach seinem Ende nehmen dann diese Zeit:

```fuga clean value=Ton[gong@0.0],Ton[gong@0.01666666753590107]
(Sound gong :file "gong.wav")
(audio gong)
;; @ 0 gong (Sound :duration 1.5)
```

```fuga clean value=false,false,true
(Sound klick :file "klick.wav")
(ended? klick)
;; @ 0 klick (Sound :duration 0.03)
```
