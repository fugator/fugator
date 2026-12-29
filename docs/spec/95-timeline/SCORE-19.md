---
type: rule
id: SCORE-19
title: "Sonst rückt der Stand vor"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_record` in [[SCORE-17]]"
---
# SCORE-19 Sonst rückt der Stand vor

> Sonst ist `k` der Stand von `(record s k x)`, außer wo [[SCORE-26]] gilt.

Aus der Durchsicht des Dokuments ([[ADR-0195]]). „Sonst“ heißt, wo nicht [[SCORE-18]] gilt; der Stand rückt auch vor, wenn kein neuer Clip beginnt. Die 1 steht von 0 s bis 2 s; an 1 s ist dann nichts mehr zu schreiben, an 2 s schon:

```fuga clean value=[[1]|[1|2]]
(let [s (record (record (score Int) (seconds 0) 1) (seconds 2) 1)
      f (fn [s] (for-each [c (clips s)] c.what))]
  [(f (record s (seconds 1) 2)) (f (record s (seconds 2) 2))])
```
