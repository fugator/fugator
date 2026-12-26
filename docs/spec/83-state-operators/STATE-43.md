---
type: rule
id: STATE-43
title: "Was ein Operator mit Zustand annimmt"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`into_cell` in [[STATE-24]], [[STATE-28]] und [[FADE-29]]; `changed?` in [[STATE-06]] behält `x`, wie es ist"
---
# STATE-43 Was ein Operator mit Zustand annimmt

> Was ein Operator für die nächste Aktivierung behält, nimmt er an wie eine Zelle, außer dem Wert, mit dem `changed?` und `debounce` vergleichen.

Satz N14 zu W7 ([[ADR-0162]]). Im Tick selbst gibt der Operator, was er rechnet; danach rechnet er mit dem alten Wert weiter. `x` ist 2.0 und nur in Tick 3 NaN:

```fuga clean value=2.0,2.0,NaN,2.0,2.0
(let [t (+ (prev t 0) 1)]
  (smooth (if (= t 3) (/ 0.0 0.0) 2.0) 0.5))
```

`changed?` und `debounce` vergleichen mit dem Wert, den `x` wirklich hatte, bitweise ([[STATE-06]]): Ein NaN, das steht, ändert sich nicht. `x` ist 1.0, NaN, NaN, 2.0:

```fuga clean value=false,true,false,true
(let [t (+ (prev t 0) 1)]
  (changed? (if (= t 1) 1.0 (if (< t 4) (/ 0.0 0.0) 2.0))))
```

`x` ist 1.0 und ab Tick 4 NaN; zwei Ticks nach der Änderung sind 0.02 Sekunden um:

```fuga clean value=1.0,1.0,1.0,1.0,1.0,NaN
(let [t (+ (prev t 0) 1)]
  (debounce (if (< t 4) 1.0 (/ 0.0 0.0)) 0.02))
```

Ist noch nichts angenommen, beginnt der Operator neu ([[FINITE-12]]). `x` ist zweimal Unendlich, dann 3.0, 4.0, 5.0, 6.0, was nie zur Ruhe kommt:

```fuga clean value=inf,inf,3.0,3.0,3.0,3.0
(let [t (+ (prev t 0) 1)]
  (debounce (if (< t 3) (/ 1.0 0.0) (float t)) 0.02))
```

Auch die Werte, mit denen ein Zweig von `xfade` ausblendet, sind gehalten ([[FADE-35]]); `c` ist in Tick 2 NaN, und ab Tick 3 blendet der Zweig mit dem Wert aus Tick 1 aus:

```fuga clean value=1.0,NaN,0.75,0.5,0.25,0.0
(defenum Licht (Farbe Float) (Schwarz))
(let [t (+ (prev t 0) 1)
      m (if (= t 1) (Farbe 1.0) (if (= t 2) (Farbe (/ 0.0 0.0)) (Schwarz)))]
  (xfade m :time 0.06666667 ((Farbe c) c) ((Schwarz) 0.0)))
```
