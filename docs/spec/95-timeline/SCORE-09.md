---
type: rule
id: SCORE-09
title: "Der spätere Clip"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`clips_holding` in [[95-timeline]] hält die Folge aus [[SCORE-08]]"
---
# SCORE-09 Der spätere Clip

> Von zwei Clips einer Partitur ist der spätere, der in `(clips s)` weiter hinten steht.

Aus dem Dokument des Pakets ([[ADR-0195]]). Der spätere ist also, wer später beginnt, und bei gleicher Zeit, wer die höhere Nummer hat:

```fuga clean value=[1|3]
(let [w (fn [s k] (match (score-at s (seconds k)) ((Some c) c.what) (_ 0)))]
  [(w (score [(clip 1 (seconds 2)) (clip 2 (seconds 0))]) 5)
   (w (score [(clip 2 (seconds 2)) (clip 3 (seconds 2))]) 5)])
```
