---
type: rule
id: SCORE-41
title: "Zahlen in einer Partitur"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`opened` in [[FINITE-06]]"
---
# SCORE-41 Zahlen in einer Partitur

> Was eine Zelle an einer Partitur nicht annimmt, sucht sie je Clip nach seiner Nummer.

Aus der Durchsicht des Dokuments ([[ADR-0195]]). An einer Liste zählt der Platz ([[FINITE-06]]); in einer Partitur verschiebt ein Griff die Plätze. In Tick 1 legt ein Editor eine 9 davor und macht aus der 2 ein NaN: Die 2 bleibt, was sie war, und niemand bekommt den Wert eines anderen.

```fuga clean value=[1.0|2.0],[9.0|1.0|2.0],[9.0|1.0|2.0]
(let [n (+ (prev n -1) 1)
      s (edit (prev s (score [(clip 1.0 (seconds 1)) (clip 2.0 (seconds 2))]))
              (if (= n 1) [(Insert (clip 9.0 (seconds 0))) (Replace 1 (clip (/ 0.0 0.0) (seconds 2)))] (list (Edit Float))))]
  (for-each [c (clips s)] c.what))
```
