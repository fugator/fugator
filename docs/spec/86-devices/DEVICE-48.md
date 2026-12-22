---
type: rule
id: DEVICE-48
title: "age vor der ersten Nachricht"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`eval_age` in [[DEVICE-47]]"
---
# DEVICE-48 age vor der ersten Nachricht

> Vor der ersten Nachricht ist `(age g)` die Zeit, seit das Gerät im Programm steht.

Satz N48 zu P10 ([[ADR-0124]]). Eine unendliche Dauer gibt es nicht ([[TIME-02]]). Wer sichergehen will, fragt dazu `ready?`.

```fuga clean value=0,2,4
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(round-int (* 120.0 (seconds (age sensor))))
```

Ein Swap bringt nach zwei Ticks das Gerät `b`; seine Zeit beginnt mit ihm, die von `a` läuft weiter:

```fuga value=0,2,0,2,4
(Gpio a :pin 17)
(round-int (* 120.0 (seconds (age a))))
;; === swap 2
(Gpio a :pin 17)
(Gpio b :pin 18)
(round-int (* 120.0 (seconds (age b))))
```
```fuga value=0,2,4,6,8
(Gpio a :pin 17)
(round-int (* 120.0 (seconds (age a))))
;; === swap 2
(Gpio a :pin 17)
(Gpio b :pin 18)
(+ 0 (round-int (* 120.0 (seconds (age a)))))
```
