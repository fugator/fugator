---
type: rule
id: GPU-55
title: ":delay k liefert den Wert von genau k Ticks davor"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "eval_readback in [[GPU-53]]."
---
# GPU-55 :delay k liefert den Wert von genau k Ticks davor

> `(readback g start :delay k)` liefert den Wert von `g` von genau k Ticks davor, in den ersten k Ticks `start`.

Satz N16 zu P6, Karte 9 „A: :latest wie :delay 1“ ([[ADR-0058]]). Das Beispiel zu P6: `t` und `g` sind in den Ticks 1 bis 5 gleich 1.0 bis 5.0:

```fuga clean value=0.0,0.0,1.0,2.0,3.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      g (mean (generate (rel 1.0) (fn [p] t)) :else 0.0)]
  (readback g 0.0 :delay 2))
```
