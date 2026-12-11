---
type: rule
id: EACH-30
title: "prev im for-each über Events ist ein Fehler"
status: decided
source: "befunde E3"
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Events kommen aus Ports, und die kennt das Modell nicht (Kasten `ports` in [[60-islands]])"
---
# EACH-30 `prev` im `for-each` über Events ist ein Fehler

> `prev` im `for-each` über `(Events T)` ist ein Fehler.

Der Satz aus E3 in `korpus/befunde.md`, wörtlich. kern 4.5 Nr. 4 sagt „Zustand im Körper eines `for-each` über Events ist ein Fehler (E3, F08).“; wo kern anders lautet als die Befunde, gilt deren Wortlaut, und Z15 macht ihn zur Regel ([[ADR-0052]]). Welcher Fehler es ist und was außer `prev` darunter fällt, sagen [[EACH-31]] und [[EACH-32]]. Ein Event lebt nur einen Tick; ein Zustand, der ihm folgen soll, hat nichts, woran er hängt. Das Modell hält schon am Port an:

```fuga clean open=library
(let [pen (port stift pen)]
  (for-each [e pen] (prev e 0)))
```
