---
type: rule
id: PURE-48
title: "An der Zeit scheitert nichts"
status: proposed
source: "kern 3 Nr. 6 (Nachtrag vom 02.12.2026, NE)"
implementation: "kein eigener Code: Das Modell kennt keine Zeit, an der eine Rechnung scheitern könnte; es zählt nur die Tiefe ([[PURE-31]])"
---
# PURE-48 An der Zeit scheitert nichts

> An der Zeit scheitert dagegen nichts.

Der letzte Satz des Nachtrags vom 02.12.2026 zu `kern.md` 3 Nr. 6. „Dagegen“ stellt ihn neben die Grenzen der Tiefe und der Größe; die lassen sich genau zählen und hängen an keiner Uhr ([[PURE-30]]). Wie lange ein Tick rechnet, lässt keinen Ausdruck scheitern.

`fib` ruft sich für `(fib 4)` neunmal auf, nie tiefer als vier Aufrufe, und ergibt 3, wie lange das auch dauert:

```fuga clean value=3
(defop fib [(n Int)] -> Int (if (< n 2) n (+ (fib (- n 1)) (fib (- n 2)))))
(fib 4)
```
