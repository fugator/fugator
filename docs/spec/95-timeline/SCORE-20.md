---
type: rule
id: SCORE-20
title: "Was schon läuft, läuft weiter"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_record` in [[SCORE-17]]"
---
# SCORE-20 Was schon läuft, läuft weiter

> Ist der späteste Clip von `s` dann offen und hält er `x`, hat `(record s k x)` die Clips von `s`.

Aus dem Dokument des Pakets ([[ADR-0195]]). „Dann“ heißt: wo [[SCORE-19]] gilt. Offen heißt: `until` ist `(None)`. So schreibt ein Programm in jedem Tick mit, und die Partitur wächst nur, wenn sich etwas ändert:

```fuga clean value=1,1,2,2,2
(defenum Look (Ruhe) (Welle (tempo Float)))
(let [n   (+ (prev n -1) 1)
      log (record (prev log (score Look)) (seconds n) (if (< n 2) (Ruhe) (Welle 0.5)))]
  (count (clips log)))
```

Verglichen wird der ganze Wert, auch die Zahl darin:

```fuga clean value=1,1,2,3,3
(defenum Look (Ruhe) (Welle (tempo Float)))
(let [n   (+ (prev n -1) 1)
      log (record (prev log (score Look)) (seconds n) (Welle (if (< n 2) 0.5 (if (= n 2) 0.75 1.0))))]
  (count (clips log)))
```
