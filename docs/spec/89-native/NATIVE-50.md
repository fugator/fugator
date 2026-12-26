---
type: rule
id: NATIVE-50
title: "Ein Pool an nativem Code"
status: proposed
decisions:
  - "[[ADR-0168]]"
implementation: "keiner: Den Typ `(Pool T)` in einer Signatur liest das Modell nicht (Kasten `library` in [[73-library]])"
---
# NATIVE-50 Ein Pool an nativem Code

> Einen Pool in der Signatur prüft der Aufruf: Ein nativer Operator auf der CPU nimmt nur einen mit `:domain :cpu`, einer mit `:domain :gpu` jeden.

Antwort 1 auf [[NR-181]] ([[ADR-0168]]). Der Typ `(Pool T)` sagt nicht, wo der Pool liegt; das sagt der Pool, den der Aufruf gibt ([[GPU-02]]). Einem Operator auf der GPU darf man auch einen der CPU geben, er geht als Upload hin wie eine Zahl.

Von Hand gibt der Aufruf mit `teilchen` einen Fehler und der mit `liste` nicht; das Modell liest den Typ `(Pool T)` noch nicht und hält an:

```fuga clean open=library
(defnative zaehle [(ps (Pool Float))] -> Int
  :crate "fugator-test" :symbol "zaehle")
(let [liste (pool Float :capacity 2 :domain :cpu)
      teilchen (pool Float :capacity 2)]
  (+ (zaehle liste) (zaehle teilchen)))
```
