---
type: rule
id: GPU-59
title: "Der Startwert gilt, bis der erste Wert der GPU da ist"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "eval_readback in [[GPU-53]]: die Zelle (Ort, READBACK)."
---
# GPU-59 Der Startwert gilt, bis der erste Wert der GPU da ist

> Der Startwert eines `readback` wird im ersten Tick seines Kontexts gerechnet und gilt, bis der erste Wert der GPU da ist.

Satz N36 zu P15, eine Lesart ([[ADR-0058]]). Das Beispiel zu P15: `t` zählt die Ticks, 0.0, 1.0, 2.0 und so weiter, und der Mittelwert ist 2.5. Der Startwert wird im ersten Tick gerechnet und gilt, solange kein Wert der GPU da ist; wer ihn in jedem Tick neu rechnet, bekäme 0.0, 1.0, 2.5, 2.5:

```fuga clean value=0.0,0.0,2.5,2.5 size=2x1
(let [t (prev u 0.0)
      u (+ t 1.0)
      a (generate (rel 1.0) (fn [p] (+ 2.0 p.uv.x)))]
  (readback (mean a :else 0.0) t :delay 2))
```

Beginnt der Zustand neu, wird auch der Startwert neu gerechnet ([[RESET-02]]):

```fuga clean value=0.0,1.0,2.0,2.5 size=2x1
(let [t (prev u 0.0)
      u (+ t 1.0)
      a (generate (rel 1.0) (fn [p] (+ 2.0 p.uv.x)))]
  (reset-when (< t 2.5) (readback (mean a :else 0.0) t)))
```
