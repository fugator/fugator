---
type: rule
id: SCORE-33
title: "Eine Nummer, die es nicht gibt"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`edited` in [[SCORE-29]]"
---
# SCORE-33 Eine Nummer, die es nicht gibt

> Hat kein Clip der Partitur die Nummer `n`, ändern `(Remove n)` und `(Replace n c)` nichts.

Karte 4 des Pakets ([[ADR-0195]]). Zwei Hände können denselben Clip im selben Tick wegnehmen und ändern; keine macht damit einen Fehler:

```fuga clean value=[1|0]
(let [f (fn [es] (count (clips (edit (score [(clip 1 (seconds 0))]) es))))]
  [(f [(Remove 5) (Replace 5 (clip 2 (seconds 0))) (Remove -1)])
   (f [(Remove 0) (Replace 0 (clip 2 (seconds 0)))])])
```
