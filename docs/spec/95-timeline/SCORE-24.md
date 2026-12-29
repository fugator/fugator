---
type: rule
id: SCORE-24
title: "Derselbe Look noch einmal"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_record` in [[SCORE-17]]"
---
# SCORE-24 Derselbe Look noch einmal

> Mit `:from t` beginnt auch dann ein neuer Clip, wenn der offene `x` hält und seine Zeit an `k` nicht `t` ist.

Aus dem Dokument des Pakets ([[ADR-0195]]). So steht derselbe Blitz zweimal in der Mitschrift, wenn er zweimal kam; hier beginnt er bei 0 s und bei 2 s:

```fuga clean value=[0],[0],[0|2],[0|2]
(let [n   (+ (prev n -1) 1)
      t   (if (< n 2) n (- n 2))
      log (record (prev log (score Int)) (seconds n) 9 :from (seconds t))]
  (for-each [c (clips log)] (round-int (seconds c.at))))
```

Ohne `:from` ist es ein langer:

```fuga clean value=[0],[0],[0],[0]
(let [n   (+ (prev n -1) 1)
      log (record (prev log (score Int)) (seconds n) 9)]
  (for-each [c (clips log)] (round-int (seconds c.at))))
```
