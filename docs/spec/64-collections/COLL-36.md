---
type: rule
id: COLL-36
title: "filter über einen Pool leert Plätze"
status: decided
source: "kern 5.3 Nr. 4 (E11)"
decisions:
  - "[[ADR-0052]]"
implementation: "`eval_filter` in [[COLL-33]]"
---
# COLL-36 `filter` über einen Pool leert Plätze

> `filter` über einen Pool leert Plätze und schiebt nicht zusammen.

Der erste Satz von kern 5.3 Nr. 4, wörtlich ([[ADR-0052]], Z15). Die Plätze 1 und 3 werden leer, und die 2 bleibt an Platz 2:

```fuga clean value=<0|_|2|_>
(filter (pool Int :capacity 4 :domain :cpu :init (fn [i] i))
        (fn [p] (= (mod p 2) 0)))
```

Die übrigen Elemente behalten ihre Platznummer (dieses und das nächste Beispiel kamen mit [[ADR-0080]] von [[COLL-37]]):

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
