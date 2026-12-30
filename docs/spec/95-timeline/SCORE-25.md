---
type: rule
id: SCORE-25
title: "Kein Clip ohne Dauer"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_record` in [[SCORE-17]]"
---
# SCORE-25 Kein Clip ohne Dauer

> Endet der offene Clip dabei an der Stelle, an der er begann, fällt er weg.

Aus dem Dokument des Pakets ([[ADR-0195]]). Steht der Kopf und jemand schaltet um, sammeln sich sonst Clips, die nie gelten:

```fuga clean value=[[0|0]],[[1|1]],[[2|2]],[[3|3]]
(let [n   (+ (prev n -1) 1)
      log (record (prev log (score Int)) (seconds 1) n)]
  (for-each [c (clips log)] [c.nr c.what]))
```
