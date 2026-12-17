---
type: rule
id: SWAP-15
title: "Was ein Swap ändert"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "kern 7 Nr. 19"
implementation: "`changed` ([[69-swap]]) vergleicht den Code eines Körpers von `every-when` in beiden Fassungen, mit allem, was er aufruft; für eine Zelle sonst gilt die Zuordnung ([[SWAP-02]]), und das Modell rechnet jeden Ausdruck in jedem Tick neu, der ihn braucht"
---
# SWAP-15 Was ein Swap ändert

> Ein Swap zählt für einen Ausdruck nur dann als Änderung, wenn er dessen Code ändert (den Ausdruck oder etwas, das er aufruft) oder einen seiner Eingänge.

Aus kern 7 Nr. 19, Satz 1 ([[ADR-0074]], Satz N46). Woran man es im Modell sieht, ist der Körper eines `every-when` ([[EVERY-16]], [[EVERY-20]]). Das Beispiel aus F5: Der Swap ändert den Code von `x`, einem Eingang des Körpers, nicht den Körper; der Körper läuft im ersten Tick danach nicht, sondern wartet auf seine Bedingung:

```fuga clean value=10,10,10,10,25,25
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) x)]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      x (* t t)
      h (every-when (= t 5) x)]
  h)
```
