---
type: rule
id: GPU-57
title: ":latest ohne Echtzeit wie :delay 1"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "delay_of in [[GPU-53]]; das Modell rechnet ohne Echtzeit."
---
# GPU-57 :latest ohne Echtzeit wie :delay 1

> Mit `:latest` liefert `readback` beim Rechnen ohne Echtzeit den Wert aus dem Tick davor, im ersten Tick `start`; in Echtzeit den neuesten, der angekommen ist und mindestens einen Tick alt ist, und welcher das war, ist ein Eingang des Ticks.

Satz N18 zu P6, Karte 9 „A: :latest wie :delay 1“ ([[ADR-0058]]). Das Beispiel zu P6: ohne Angabe wie mit `:latest` und wie mit `:delay 1`:

```fuga clean value=0.0,1.0,2.0,3.0,4.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      g (mean (generate (rel 1.0) (fn [p] t)) :else 0.0)]
  (readback g 0.0))
```

In Echtzeit ist, welcher Wert angekommen ist, ein Eingang des Ticks; Echtzeit kennt das Modell nicht (Kästen `display-clock` und `journal` in [[60-islands]]).

War der Wert aus dem Tick davor keine endliche Zahl, gilt der letzte davor, der es war ([[FINITE-05]]):

```fuga clean value=0.0,1.0,1.0,3.0,4.0 size=2x1
(let [t (+ (prev t 0) 1)
      x (if (= t 2) (/ 0.0 0.0) (float t))
      g (mean (generate (rel 1.0) (fn [p] x)) :else 0.0)]
  (readback g 0.0))
```
