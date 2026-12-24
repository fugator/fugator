---
type: rule
id: STATE-23
title: "Das Alter einer Quelle"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "`eval_age` in [[DEVICE-47]]"
---
# STATE-23 Das Alter einer Quelle

> `(age q)` ist als `Duration` das Alter des letzten Werts der Quelle `q`.

Satz N23, die Antwort A auf die Karten 2 und 3 ([[ADR-0113]]). kern 4.4 Nr. 6 führt `age` in der Reihe der Operatoren auf `prev`; NE1 Punkt 2 nennt `(age q)` neben `(ok? q)` und `(ready? q)` als Status einer Quelle. Es gilt das zweite, und die Zeit seit dem Eintritt heißt `(since-enter)` ([[STATE-22]]). Wie genau gemessen wird, sagt [[DEVICE-47]]. Im ersten Tick ist es noch 0, denn vor der ersten Nachricht zählt es ab dem Start ([[DEVICE-48]]):

```fuga clean value=false
(Pen sensor)
(< 2.0 (seconds (age sensor)))
```
