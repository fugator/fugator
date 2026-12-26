---
type: rule
id: STATE-44
title: "Womit `smooth`, `debounce`, `history` und `delay` beginnen"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`refilled` in [[STATE-24]], [[STATE-28]], [[STATE-29]] und [[NATIVE-06]] mit `x` als Startwert"
---
# STATE-44 Womit `smooth`, `debounce`, `history` und `delay` beginnen

> Bei `smooth`, `debounce`, `history` und `delay` ist der Startwert der Wert, der gerade hineingeht.

Satz N7 zu W2 ([[ADR-0162]]); damit gilt auch für einen Teil, der noch nie endlich war, [[FINITE-13]]. Der linke Texel ist erst NaN und dann 5.0; er beginnt in Tick 2, wie es eine einzelne Zahl täte ([[FINITE-12]]):

```fuga clean value=2x1[NaN;1.0],2x1[5.0;1.0],2x1[5.0;1.0] size=2x1
(let [t (+ (prev t 0) 1)]
  (smooth (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (if (= t 1) (/ 0.0 0.0) 5.0) 1.0))) 0.05))
```

```fuga clean value=NaN,5.0,5.0
(let [t (+ (prev t 0) 1)]
  (smooth (if (= t 1) (/ 0.0 0.0) 5.0) 0.05))
```

`debounce` hat für das zweite Element noch kein Ergebnis und nimmt es aus dem, was hineingeht, sobald es endlich ist; das erste bleibt bei 1.0:

```fuga clean value=[1.0|inf],[1.0|6.0],[1.0|6.0]
(let [t (+ (prev t 0) 1)]
  (debounce [(float t) (if (= t 1) (/ 1.0 0.0) (+ 4.0 (float t)))] 0.02))
```

`history` und `delay` füllen ältere Einträge ebenso:

```fuga clean value=[[NaN]|[NaN]],[[2.0]|[2.0]],[[3.0]|[2.0]]
(let [t (+ (prev t 0) 1)]
  (history [(if (= t 1) (/ 0.0 0.0) (float t))] :depth 2))
```

```fuga clean value=[NaN],[2.0],[2.0],[3.0]
(let [t (+ (prev t 0) 1)]
  (delay [(if (= t 1) (/ 0.0 0.0) (float t))] 0.017))
```
