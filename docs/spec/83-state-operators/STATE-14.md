---
type: rule
id: STATE-14
title: "Dasselbe Element"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "`named_elements` in [[STATE-11]] mit `ranked` aus [[EACH-28]]"
---
# STATE-14 Dasselbe Element

> Für `added` und `removed` sind zwei Elemente dasselbe, wenn ihr Schlüssel und ihr Rang unter denen mit gleichem Schlüssel dieselben sind.

Satz N14 zu W1 ([[ADR-0113]]), wie [[FADE-47]] für `retain` und [[EACH-28]] für `for-each`. Die zweite 1 in `[1 1]` ist ein anderes Element als die erste:

```fuga clean value=[],[],[1],[]
(let [t (+ (prev t 0) 1)]
  (added (if (< t 3) [1] [1 1]) :key (fn [x] x)))
```

```fuga clean value=[],[1]
(let [t (+ (prev t 0) 1)]
  (removed (if (< t 2) [1 1] [1]) :key (fn [x] x)))
```

Fällt von zwei Gleichen das erste weg, fehlt nach dem Rang das zweite, mit seinem letzten Wert:

```fuga clean value=[],[2.0]
(defrecord Gast (nr Int) (x Float))
(let [t (+ (prev t 0) 1)
      gaeste (if (= t 1) [(Gast :nr 7 :x 1.0) (Gast :nr 7 :x 2.0)] [(Gast :nr 7 :x 2.0)])]
  (for-each [g (removed gaeste :key (fn [g] g.nr))] g.x))
```
