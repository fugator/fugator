---
type: rule
id: STATE-27
title: "Am Ziel"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "`step_smooth` in [[STATE-24]] mit `same_bits` aus [[STATE-06]]; über einem Raster hält das Modell an"
---
# STATE-27 Am Ziel

> War das Ergebnis der vorigen Aktivierung bitweise x, ist `(smooth x t)` x, über einem Raster Texel für Texel.

Satz N27 zu W2 und W5 ([[ADR-0113]]). `(lerp a a w)` ist auf dem Bit nicht immer `a`; ohne diesen Satz stünde ein Regler, den niemand anfasst, oft ein Bit neben seinem Wert, und was daran hängt, rechnete neu. Und er macht den häufigsten Fall auch ohne [[NR-77]] bestimmt.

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

Verglichen wird auf das Bit: 0.0 und -0.0 sind verschieden, und dort rechnet `exp` mit.

```fuga clean open=NR-77 ticks=2
(let [t (+ (prev t 0) 1)]
  (smooth (if (< t 2) 0.0 -0.0) 0.1))
```

Ob über einem Raster gemischt wird, sagt [[STATE-24]].
