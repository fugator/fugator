---
type: rule
id: LINE-45
title: "Wo kein Clip liegt"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`laid_in_turn` in [[95-timeline]]"
---
# LINE-45 Wo kein Clip liegt

> Gilt an `k` kein `Clip` einer solchen Spur, ist `(track t.s k :else x)` `x`.

Karte 9 des Pakets ([[ADR-0195]]): „Den Wert, den du dazuschreibst“. Vor dem ersten, in der Lücke und nach dem letzten:

```fuga clean value=[7.0|1.0|7.0|2.0|7.0]
(Timeline stueck
  (Track licht (Clip (fn [t] 1.0) 0:01 :until 0:02) (Clip (fn [t] 2.0) 0:03 :until 0:04)))
(for-each [s [0.0 1.0 2.0 3.0 4.0]] (track stueck.licht (seconds s) :else 7.0))
```

Derselbe Zettel kann an zwei Stellen Verschiedenes dazuschreiben:

```fuga clean value=[0.0|1.0]
(Timeline stueck (Track licht (Clip (fn [t] 0.5) 0:01)))
[(track stueck.licht (seconds 0.0) :else 0.0) (track stueck.licht (seconds 0.0) :else 1.0)]
```
