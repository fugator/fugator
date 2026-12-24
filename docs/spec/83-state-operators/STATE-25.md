---
type: rule
id: STATE-25
title: "Wo `smooth` beginnt"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "`step_smooth` in [[STATE-24]]: Die Zelle ist leer"
---
# STATE-25 Wo `smooth` beginnt

> Bei der ersten Aktivierung und nach einem Reset ist `(smooth x t)` x.

Satz N25 zu W5 ([[ADR-0113]]): „kein Sprung am Anfang“, sagt der Kommentar in `korpus/08-smooth`.

```fuga clean value=0.800000011920929
(smooth 0.8 0.05)
```

```fuga clean value=1.0,1.0,5.0,5.0
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (smooth (if (< t 3) 1.0 5.0) 0.1)))
```

Nach einer Pause ist es nicht die erste Aktivierung; es läuft von dort weiter, wo es stand. Hier pausiert der Zweig in Tick 2, und x steht:

```fuga clean value=1.0,0.0,1.0
(let [t (+ (prev t 0) 1)]
  (if (= t 2) 0.0 (smooth 1.0 0.1)))
```

Steht x danach woanders, zählt für den Schritt nur der Tick, in dem es wieder rechnet, nicht die Pause:

```fuga clean value=1.0,0.0,1.6140730381011963
(let [t (+ (prev t 0) 1)]
  (if (= t 2) 0.0 (smooth (if (< t 2) 1.0 5.0) 0.1)))
```
