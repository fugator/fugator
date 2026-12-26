---
type: rule
id: STATE-27
title: "Am Ziel"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "`step_smooth` in [[STATE-24]] mit `same_bits` aus [[STATE-06]]"
---
# STATE-27 Am Ziel

> War das Ergebnis der vorigen Aktivierung bitweise x, ist `(smooth x t)` x, über einem Raster Texel für Texel.

Satz N27 zu W2 und W5 ([[ADR-0113]]). `(lerp a a w)` ist auf dem Bit nicht immer `a`; ohne diesen Satz stünde ein Regler, den niemand anfasst, oft ein Bit neben seinem Wert, und was daran hängt, rechnete neu.

```fuga clean value=0.800000011920929,0.800000011920929,0.800000011920929,0.800000011920929
(smooth 0.8 0.05)
```

Ein Bit daneben ohne den Satz, mit einem Gewicht von Hand:

```fuga clean value=0.699999988079071,0.7000000476837158
(let [a 0.7
      y (lerp (prev y a) a 0.15)
      t (+ (prev t 0) 1)]
  (if (< t 2) a y))
```

Verglichen wird auf das Bit: 0.0 und -0.0 sind verschieden, und dort rechnet `lerp`; bei -0.0 kommt es von 0.0 aus nie an:

```fuga clean value=0.0,0.0,0.0
(let [t (+ (prev t 0) 1)]
  (smooth (if (< t 2) 0.0 -0.0) 0.1))
```

Über einem Raster steht jeder Texel für sich. Der linke hier ist am Ziel und bleibt 0.12, während der rechte läuft; ohne den Satz stünde links im zweiten Tick 0.11999998986721039:

```fuga clean value=2x1[0.11999999731779099;0.75],2x1[0.11999999731779099;0.6732408404350281] size=2x1
(let [t (+ (prev t 0) 1)]
  (smooth (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) 0.12 (if (< t 2) 0.75 0.25)))) 0.1))
```

Das gilt auch, wo das Programm für das Raster eine eigene Instanz von `Lerp` schreibt; sie sagt nur, was an den anderen Texeln herauskommt:

```fuga clean value=2x1[0.11999999731779099;0.75],2x1[0.11999999731779099;0.15351825952529907] size=2x1
(instance Lerp (Texture Float) (lerp [a b w] (fill (rel 1.0) w)))
(let [t (+ (prev t 0) 1)]
  (smooth (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) 0.12 (if (< t 2) 0.75 0.25)))) 0.1))
```

Am Ziel wird nicht gemischt, also auch keine Instanz gefragt; diese hier teilte dort durch 0.0:

```fuga clean value=1.0,1.0
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (/ w (- b.n a.n)))))
(let [s (smooth (Stufe :n 1.0) 0.1)]
  s.n)
```

Auch hier ist das Ergebnis der vorigen Aktivierung das letzte endliche ([[STATE-43]]):

```fuga clean value=0.800000011920929,NaN,0.800000011920929
(let [t (+ (prev t 0) 1)
      x (if (= t 2) (/ 0.0 0.0) 0.8)]
  (smooth x 0.1))
```
