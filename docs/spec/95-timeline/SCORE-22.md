---
type: rule
id: SCORE-22
title: "Der offene Clip endet"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_record` in [[SCORE-17]]"
---
# SCORE-22 Der offene Clip endet

> Ist der späteste Clip von `s` dabei offen, endet er an `k`.

Aus dem Dokument des Pakets ([[ADR-0195]]). Dabei heißt: wo in `(record s k x)` ein neuer beginnt ([[SCORE-21]]). Ein Ende, das er schon hat, bleibt; die Lücke bis `k` ist eine Lücke:

```fuga clean value=[[4|-1]|[2|-1]]
(let [e (fn [s] (for-each [c (clips s)] (match c.until ((Some u) (round-int (seconds u))) (_ -1))))]
  [(e (record (score [(clip 1 (seconds 0))]) (seconds 4) 2))
   (e (record (score [(clip 1 (seconds 0) :until (Some (seconds 2)))]) (seconds 4) 2))])
```

Nur der späteste: Ein offener Clip, auf dem ein anderer liegt, bleibt offen.

```fuga clean value=[-1|2|-1]
(let [s (score [(clip 1 (seconds 0)) (clip 2 (seconds 1) :until (Some (seconds 2)))])]
  (for-each [c (clips (record s (seconds 4) 3))] (match c.until ((Some u) (round-int (seconds u))) (_ -1))))
```
