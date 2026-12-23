---
type: rule
id: STATE-23
title: "Das Alter einer Quelle"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "noch keine: `age` kommt mit `ok?` und `ready?` im Paket Geräte und Ausgänge (Kasten `library` in [[20-expressions]])"
---
# STATE-23 Das Alter einer Quelle

> `(age q)` ist als `Duration` das Alter des letzten Werts der Quelle `q`.

Satz N23, die Antwort A auf die Karten 2 und 3 ([[ADR-0113]]). kern 4.4 Nr. 6 führt `age` in der Reihe der Operatoren auf `prev`; NE1 Punkt 2 nennt `(age q)` neben `(ok? q)` und `(ready? q)` als Status einer Quelle. Es gilt das zweite, und die Zeit seit dem Eintritt heißt `(since-enter)` ([[STATE-22]]). Wie genau gemessen wird und wo der Name liegt, sagt das Paket Geräte und Ausgänge; bis dahin hält das Modell an `age` an:

```fuga clean open=library
(Pen sensor)
(< 2.0 (seconds (age sensor)))
```
