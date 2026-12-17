---
type: rule
id: FADE-32
title: "Der Schritt"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`timed` in [[FADE-29]], mit `tick_dt` aus [[EVERY-07]]"
---
# FADE-32 Der Schritt

> Danach steigt in jedem Tick, in dem er läuft, das Gewicht des Falls, den der Wert hat, um die Zeit von `tick-dt` in Sekunden geteilt durch t, jedes andere fällt um dasselbe, und jedes bleibt zwischen 0 und 1.

Aus P4 ([[ADR-0070]]). Die Zeit von `tick-dt` in Sekunden ist die nächste Zahl in binary32; in `main` 0.01666666753590107, geteilt durch 0.05 also 0.3333333432674408. Der erste Schritt fällt schon im Tick des Wechsels:

```fuga clean value=1.0,1.0,0.7499999403953552,0.5,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time 0.05 ((Hell) 1.0) ((Dunkel) 0.25)))
```

In einem Zweig, der pausiert, steht die Blende (kern 7 Nr. 10); im vierten Tick läuft der Zweig nicht:

```fuga clean value=1.0,1.0,0.8125,0.0,0.625,0.4375,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (if (= t 4) 0.0 (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25))))
```

Im Körper eines `every-when` ist `tick-dt` die Zeit seit dem letzten Lauf ([[EVERY-07]]). Der Körper läuft in den Ticks 1, 2, 4 und 6, und im vierten Tick ist der Schritt 0.5:

```fuga clean value=1.0,1.0,1.0,0.625,0.625,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (every-when (= (mod t 2) 0) (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25))))
```

t liest er in jedem Tick, in dem er läuft; ändert sich t, ändert sich der Schritt. Hier ist t im dritten Tick 0.06666667 und danach 0.033333335, der Schritt also erst 0.25, dann 0.5:

```fuga clean value=1.0,1.0,0.8125,0.4375,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time (if (< t 4) 0.06666667 0.033333335) ((Hell) 1.0) ((Dunkel) 0.25)))
```
