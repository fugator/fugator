---
type: rule
id: INCR-27
title: "Zustand läuft, ob jemand ihn braucht oder nicht"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 4.1 Nr. 6, Nachtrag vom 02.12.2026 (NE Schritt 3)"
implementation: "`rooted` und `waiting` in [[INCR-01]]: Eine Bindung, in der eine Zelle entsteht oder deren Zelle ein `prev` liest, wartet nicht"
---
# INCR-27 Zustand läuft, ob jemand ihn braucht oder nicht

> Ob Zustand läuft, hängt nie daran, ob jemand seinen Wert braucht oder ansieht.

Aus dem Nachtrag vom 02.12.2026 zu kern 4.1 Nr. 6, wörtlich ([[ADR-0085]], Z1); die ersten beiden Sätze von Nr. 6 trägt [[PREV-03]]. Den Teil „oder ansieht“ zeigt das Modell nicht, denn in ihm sieht niemand hin. In den Ticks 1 und 2 braucht `main` `x` nicht, aber die Zelle von `(prev x 0)` läuft und braucht `x`; würde `x` erst in Tick 3 gerechnet, wäre der Wert 0, 0, 1, 2:

```fuga clean value=0,0,3,4
(let [n (+ (prev n 0) 1)
      x (+ 1 (prev x 0))]
  (if (< n 3) 0 x))
```

Eine Zelle in einer Bindung, die niemand braucht, läuft ebenso:

```fuga clean value=0,0,3,4
(let [n (+ (prev n 0) 1)
      y (let [c (+ (prev c 0) 1)] c)]
  (if (< n 3) 0 y))
```
