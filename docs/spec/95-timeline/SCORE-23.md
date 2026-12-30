---
type: rule
id: SCORE-23
title: "Mitschreiben mit seiner Zeit"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_record` in [[SCORE-17]]"
---
# SCORE-23 Mitschreiben mit seiner Zeit

> Ein neuer Clip von `(record s k x :from t)` hat an `k` die Zeit `t`, einer ohne `:from` null Sekunden.

Aus dem Dokument des Pakets ([[ADR-0195]]). Beginnt die Mitschrift mitten in einer Welle, die schon 7 s läuft, spielt die Partitur sie von dort ab:

```fuga clean value=[7.0|8.0|0.0|1.0]
(let [a (record (score Int) (seconds 3) 1 :from (seconds 7))
      b (record (score Int) (seconds 3) 1)
      f (fn [s k] (play s (seconds k) (fn [x t] (seconds t)) :else -1.0))]
  [(f a 3) (f a 4) (f b 3) (f b 4)])
```
