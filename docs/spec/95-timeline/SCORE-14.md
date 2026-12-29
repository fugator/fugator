---
type: rule
id: SCORE-14
title: "Die Blende in einer Partitur"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_play` in [[SCORE-12]], `laid_in_turn` in [[95-timeline]]"
---
# SCORE-14 Die Blende in einer Partitur

> Ist der späteste Clip `c` von `s`, der an `k` gilt, in einer Blende, ist `(play s k f :else x)` `(lerp m v u)`, mit m dem, was ohne ihn dort gälte, v = `(f c.what t)` und u dem Anteil seiner Blende, wo beide laufen dem Produkt der beiden.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie an einer Spur ([[LINE-48]]). Über einer 1 blendet eine 3 von 4 s bis 6 s ein und von 8 s bis 10 s aus:

```fuga clean value=[1.0|1.0|2.0|3.0|2.0|1.0]
(let [s (score [(clip 1.0 (seconds 0))
                (clip 3.0 (seconds 4) :until (Some (seconds 10)) :fade-in (seconds 2) :fade-out (seconds 2))])]
  (for-each [k [3.0 4.0 5.0 6.0 9.0 10.0]] (play s (seconds k) (fn [x t] x) :else 0.0)))
```

Liegt ein späterer Clip ganz da, ist von der Blende darunter nichts zu sehen:

```fuga clean value=5.0
(play (score [(clip 1.0 (seconds 0) :until (Some (seconds 10)) :fade-in (seconds 4)) (clip 5.0 (seconds 1))]) (seconds 2) (fn [x t] x) :else 0.0)
```

Liegt nichts darunter, blendet er über `x`; laufen beide zugleich, ist es ½ mal ½ von 4:

```fuga clean value=[1.0|2.0]
(let [s (score [(clip 4.0 (seconds 0) :until (Some (seconds 4)) :fade-in (seconds 4) :fade-out (seconds 4))])]
  [(play s (seconds 2) (fn [x t] x) :else 0.0)
   (play (score [(clip 4.0 (seconds 0) :fade-in (seconds 4))]) (seconds 2) (fn [x t] x) :else 0.0)])
```
