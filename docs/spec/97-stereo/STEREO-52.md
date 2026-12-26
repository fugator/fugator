---
type: rule
id: STEREO-52
title: "Eine Summe an einer Stelle"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`eval_pan` in [[STEREO-47]]"
---
# STEREO-52 Eine Summe an einer Stelle

> An einer Summe legt `pan` jede ihrer Stimmen an die Stelle.

Satz N52 zu P10 ([[ADR-0161]]).

```fuga clean value=Ton[film@1.0(-1.0)|0.5*gong@1.0(-1.0)]
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(let [t (seconds 1.0)]
  (pan (+ (audio film t) (* 0.5 (audio gong t))) -1.0))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 0 gong (Sound :duration 1.5)
```

Stille bleibt still:

```fuga clean value=Ton[]
(pan (silence) -1.0)
```
