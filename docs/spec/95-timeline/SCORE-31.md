---
type: rule
id: SCORE-31
title: "`(Remove n)`"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`edited` in [[SCORE-29]]"
---
# SCORE-31 `(Remove n)`

> `(Remove n)` nimmt den Clip mit der Nummer `n` aus der Partitur.

Karte 4 des Pakets ([[ADR-0195]]). Die Nummer ist nicht der Platz in `(clips s)`; hier liegt die 0 hinten:

```fuga clean value=[8]
(let [s (score [(clip 7 (seconds 5)) (clip 8 (seconds 1))])]
  (for-each [c (clips (edit s [(Remove 0)]))] c.what))
```

Nimmt jemand den offenen Clip weg, den `record` gerade schreibt, beginnt im nächsten Tick ein neuer ([[SCORE-21]]):

```fuga clean value=[[0|0]],[[0|0]],[[1|2]],[[1|2]]
(let [n   (+ (prev n -1) 1)
      log (record (edit (prev log (score Int)) (if (= n 2) [(Remove 0)] (list (Edit Int)))) (seconds n) 5)]
  (for-each [c (clips log)] [c.nr (round-int (seconds c.at))]))
```
