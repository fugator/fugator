---
type: rule
id: FINITE-29
title: "Die Argumente einer Nachricht für `OscOut`"
status: interpretation
source: "Auslegung von [[FINITE-06]] („Nicht angenommen wird die Zahl selbst“) und [[FINITE-11]], die eine `OscMessage` nicht nennen, mit [[DEVICE-91]]"
implementation: "`IN_ORDER` in [[FINITE-06]]"
---
# FINITE-29 Die Argumente einer Nachricht für `OscOut`

> Die Argumente einer `OscMessage` zählen wie Elemente einer Liste.

Eine Auslegung. Kein Satz nennt die `OscMessage` ([[DEVICE-91]]) dort, wo steht, was einzeln zählt. „Nicht angenommen wird die Zahl selbst“, außer sie ist Teil eines Vektors, einer Farbe oder eines Texels ([[FINITE-06]]); in einer Nachricht steht jede Richtung eines Vektors als Argument für sich. Das zweite Argument geht in Tick 2 also durch, und das erste behält, was an seinem Platz stand:

```fuga finding=W-ZUSTAND-03@3 value=/b[7.0|0.0],/a[1.0|1.0],/a[1.0|2.0],/a[3.0|3.0]
(let [t (+ (prev t 0) 1)
      x (if (= t 2) (/ 1.0 0.0) (float t))]
  (prev (osc "/a" (vec2 x (float t))) (osc "/b" 7.0 0.0)))
```

Was noch nie endlich war, kommt aus dem Startwert, von demselben Platz und auch bei einer anderen Adresse ([[FINITE-13]]):

```fuga finding=W-ZUSTAND-03@3 value=/b[7.0],/a[7.0|1],/a[2.0|2]
(let [t (+ (prev t 0) 1)
      x (if (= t 1) (/ 1.0 0.0) (float t))]
  (prev (osc "/a" x t) (osc "/b" 7.0)))
```
