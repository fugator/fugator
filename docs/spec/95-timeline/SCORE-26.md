---
type: rule
id: SCORE-26
title: "Was nicht endlich ist, schreibt niemand mit"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_record` in [[SCORE-17]], mit `GUARD` aus [[98-finite]]"
---
# SCORE-26 Was nicht endlich ist, schreibt niemand mit

> Ist eine Zahl in `x` nicht endlich, ist `(record s k x)` `s`.

Aus der Durchsicht des Dokuments ([[ADR-0195]]), wie eine Zelle eine solche Zahl nicht annimmt ([[FINITE-06]]). Was lief, läuft weiter, auch wenn die Zahl tief im Wert steckt:

```fuga clean value=[1.0],[1.0],[1.0],[1.0|3.0]
(let [n (+ (prev n -1) 1)
      x (if (= n 1) (/ 0.0 0.0) (if (= n 2) (/ 1.0 0.0) (if (= n 3) 3.0 1.0)))
      log (record (prev log (score Float)) (seconds n) x)]
  (for-each [c (clips log)] c.what))
```

```fuga clean value=1,1,1
(defenum Look (Ruhe) (Welle (tempo Float)))
(let [n   (+ (prev n -1) 1)
      log (record (prev log (score Look)) (seconds n) (if (= n 1) (Welle (/ 0.0 0.0)) (Ruhe)))]
  (count (clips log)))
```

Auch der Stand bleibt; an der Stelle, an der die Zahl kaputt war, geht es danach weiter:

```fuga clean value=[1|3]
(let [s (record (record (score Float) (seconds 0) 1.0) (seconds 5) (/ 0.0 0.0))]
  (for-each [c (clips (record s (seconds 2) 3.0))] (round-int c.what)))
```
