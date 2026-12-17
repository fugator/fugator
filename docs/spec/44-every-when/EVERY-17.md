---
type: rule
id: EVERY-17
title: "Das aufgelaufene tick-dt"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "N6"
implementation: "`waited` ([[EVERY-07]]) setzt die Summe nur zurück, wenn die Bedingung den Lauf brachte; ein Lauf nach dem Swap sieht, was aufgelaufen ist, und die Summe läuft weiter"
---
# EVERY-17 Das aufgelaufene tick-dt

> Er sieht das aufgelaufene `tick-dt`; die Summe läuft weiter.

Aus N6, Satz 2 ([[ADR-0074]], Satz N54). `tick-dt` als Wert kennt das Modell nicht (Kasten `time-values` in [[60-islands]]); das Beispiel P16 des Dokuments liest es, hier liest der Körper `tick-rate`, eins durch das aufgelaufene `tick-dt` ([[EVERY-07]]). Die Bedingung gilt in jedem dritten Tick; nach dem Swap läuft der Körper in Tick 5 und sieht einen Schritt, in Tick 7 läuft er wieder und sieht drei, denn die Summe lief weiter:

```fuga clean value=60.0,60.0,60.0,20.0,60.0,60.0,20.0,20.0
(let [t (+ (prev t -1) 1)
      h (every-when (= (mod t 3) 0) tick-rate)]
  h)
;; === swap 4
(let [t (+ (prev t -1) 1)
      h (every-when (= (mod t 3) 0) (+ tick-rate 0.0))]
  h)
```
