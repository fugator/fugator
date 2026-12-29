---
type: rule
id: SCORE-10
title: "Wann ein Clip einer Partitur gilt"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`end_of_clip` und `clips_holding` in [[95-timeline]]"
---
# SCORE-10 Wann ein Clip einer Partitur gilt

> Ein Clip einer Partitur gilt an `k`, wenn `k` nicht vor seinem `at` und vor seinem `until` liegt; ist `until` `(None)`, endet er nicht.

Karte 10 des Pakets ([[ADR-0195]]): „Die Ruhe läuft weiter“. Anders als auf dem geschriebenen Zettel ([[LINE-15]]) endet ein offener Clip nicht mit dem nächsten: Ein Blitz von 2 s bis 3 s liegt auf einer Ruhe, die weiterläuft.

```fuga clean value=[0|1|1|2|2|1|1]
(let [s (score [(clip 1 (seconds 1)) (clip 2 (seconds 2) :until (Some (seconds 3)))])
      w (fn [k] (match (score-at s (seconds k)) ((Some c) c.what) (_ 0)))]
  [(w 0.9) (w 1.0) (w 1.9) (w 2.0) (w 2.9) (w 3.0) (w 60.0)])
```

Einer, dessen Ende nicht nach seinem Anfang liegt, gilt nie:

```fuga clean value=[0|0]
(let [s (score [(clip 1 (seconds 2) :until (Some (seconds 1))) (clip 2 (seconds 1) :until (Some (seconds 1)))])
      w (fn [k] (match (score-at s (seconds k)) ((Some c) c.what) (_ 0)))]
  [(w 1.0) (w 2.0)])
```
