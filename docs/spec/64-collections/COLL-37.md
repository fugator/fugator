---
type: rule
id: COLL-37
title: "filter leert Plätze, ohne zu verschieben"
status: dropped
decisions:
  - "[[ADR-0052]]"
implementation: "`eval_filter` in [[COLL-33]]"
---
# COLL-37 `filter` leert Plätze, ohne zu verschieben

> `filter` leert Plätze, ohne zu verschieben.

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[COLL-36]] sagt dasselbe und nennt dazu den Pool; über eine Liste leert `filter` keine Plätze. Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Der dritte Satz von Z9 ([[ADR-0052]]); er sagt mit anderen Worten, was kern 5.3 Nr. 4 sagt ([[COLL-36]]). Die übrigen Elemente behalten ihre Platznummer:

```fuga clean value=<_|1|2>
(let [ps (filter (pool Int :capacity 3 :domain :cpu :init (fn [i] (* i 10)))
                 (fn [p] (< 0 p)))]
  (for-each [p ps :index i] i))
```

Und sie behalten ihre Generation, also ihren Zustand: Hier leert `filter` im zweiten Tick Platz 0, und der Zähler an Platz 1 zählt weiter:

```fuga clean value=<1|1>,<_|2>,<_|3>
(let [t (+ (prev t -1) 1)
      ps (filter (pool Int :capacity 2 :domain :cpu :init (fn [i] i))
                 (fn [p] (if (< 0 t) (= p 1) true)))]
  (for-each [p ps]
    (let [n (+ (prev n 0) 1)] n)))
```
