---
type: rule
id: SCORE-05
title: "Ein Clip ohne Angaben"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_clip` in [[SCORE-04]]"
---
# SCORE-05 Ein Clip ohne Angaben

> Ohne diese Angaben sind an einem `(clip x a)` `until` `(None)` und `from`, `fade-in` und `fade-out` null Sekunden; sein `nr` ist -1.

Aus dem Dokument des Pakets ([[ADR-0195]]). Seine Nummer bekommt er erst in einer Partitur ([[SCORE-06]], [[SCORE-30]]).

```fuga clean value=true
(let [c (clip 5 (seconds 4.0))]
  (= c (Clip :nr -1 :what 5 :at (seconds 4.0) :until (None) :from (seconds 0) :fade-in (seconds 0) :fade-out (seconds 0))))
```
