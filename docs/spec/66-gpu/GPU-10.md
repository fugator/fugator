---
type: rule
id: GPU-10
title: "Ein Fehler an der Stelle, mit dem Ausweg"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "Jede Regel zu 9.2 meldet an der Stelle, die es verlangt; den Text der Meldung prüft das Modell nicht."
---
# GPU-10 Ein Fehler an der Stelle, mit dem Ausweg

> Was auf der GPU nicht geht, ist ein Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Stattdessen gibt es einen Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung.“, mit der Quelle W7 Regel 2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus W7 Regel 2, wörtlich ([[ADR-0058]], Z1.7). So gilt es für jede Zeile von 9.2. `fold` über einen GPU-Pool ist `E-GPU-09` an `fold`, und die Meldung nennt ein Aggregat oder `:domain :cpu`. Das Modell prüft Code und Zeile, den Text der Meldung nicht:

```fuga finding=E-GPU-09@2
(let [ps (pool Float :capacity 8)]
  (fold 0.0 ps (fn [s x] (+ s x))))
```
