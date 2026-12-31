---
type: rule
id: SCORE-30
title: "`(Insert c)`"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`edited` in [[SCORE-29]]"
---
# SCORE-30 `(Insert c)`

> `(Insert c)` legt `c` unter der nächsten freien Nummer in die Partitur.

Karte 4 des Pakets ([[ADR-0195]]). Die Nummer, die `c` mitbringt, zählt nicht:

```fuga clean value=[[0|1]|[1|2]]
(let [c (clip 2 (seconds 5))
      s (edit (score [(clip 1 (seconds 0))]) [(Insert (with c :nr 0))])]
  (for-each [c (clips s)] [c.nr c.what]))
```
