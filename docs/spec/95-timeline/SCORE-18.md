---
type: rule
id: SCORE-18
title: "Vor dem Stand ändert `record` nichts"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_record` in [[SCORE-17]]"
---
# SCORE-18 Vor dem Stand ändert `record` nichts

> Liegt `k` vor dem Stand von `s` oder vor dem `at` ihres spätesten Clips, ist `(record s k x)` `s`.

Karte 7 des Pakets ([[ADR-0195]]): „Nur in einer Kopie“. Mitschreiben hängt nur hinten an und überschreibt nie, was schon da steht. Die Show läuft bis 3 s, springt auf 1 s zurück und läuft wieder; erst ab 3 s schreibt sie weiter. Gezeigt ist je Clip, was er trägt und wann er beginnt:

```fuga clean value=[[5|0]],[[5|0]|[6|1]],[[5|0]|[6|1]],[[5|0]|[6|1]],[[5|0]|[6|1]],[[5|0]|[6|1]],[[5|0]|[6|1]|[7|3]],[[5|0]|[6|1]|[7|3]]
(let [n   (+ (prev n -1) 1)
      k   (if (< n 4) n (- n 3))
      log (record (prev log (score Int)) (seconds k) (if (= n 0) 5 (if (< n 4) 6 7)))]
  (for-each [c (clips log)] [c.what (round-int (seconds c.at))]))
```

Ein `Loop` springt am Ende jeder Runde zurück. Von der zweiten Runde an schreibt `record` also nur noch an seinem Ende, und was dazwischen läuft, fehlt, hier die 6. Wer auch das haben will, gibt `record` eine Stelle, die nur vorwärts läuft:

```fuga clean value=[[5]|[5]],[[5]|[5]],[[5]|[5]],[[5]|[5|6]],[[5]|[5|6|5]]
(let [n    (+ (prev n -1) 1)
      k    (if (< n 3) n (- n 2))
      x    (if (= n 3) 6 5)
      a    (record (prev a (score Int)) (seconds k) x)
      b    (record (prev b (score Int)) (seconds n) x)
      f    (fn [s] (for-each [c (clips s)] c.what))]
  [(f a) (f b)])
```

Wer eine Stelle neu einspielt, beginnt eine neue Partitur. Vor dem spätesten Clip schreibt `record` auch dann nichts, wenn die Partitur noch keinen Stand hat. Ein Clip, den jemand für später eingelegt hat, hält die Mitschrift in derselben Partitur also an; Plan und Mitschrift gehören in zwei:

```fuga clean value=[[1|10]]
(for-each [c (clips (record (score [(clip 1 (seconds 10))]) (seconds 5) 2))] [c.what (round-int (seconds c.at))])
```
