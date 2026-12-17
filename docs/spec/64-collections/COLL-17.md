---
type: rule
id: COLL-17
title: "Ein for-each über einen Pool läuft über die belegten Plätze"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`members` in [[EACH-05]] und `result_of` in [[EACH-03]]"
---
# COLL-17 Ein `for-each` über einen Pool läuft über die belegten Plätze

> Ein `for-each` über einen Pool läuft über die belegten Plätze, `:index` ist die Platznummer, das Ergebnis hat dieselbe Belegung.

Der erste Satz von Z9 ([[ADR-0052]]); er sagt mit anderen Worten, was kern 5.2 Nr. 4 sagt ([[COLL-16]]). Der Index beginnt bei 0 ([[EACH-09]]). Hier ist der Index die Platznummer und nicht die Zahl der Elemente davor:

```fuga clean value=<0|_|2|_>
(let [ps (filter (pool Int :capacity 4 :domain :cpu :init (fn [i] i))
                 (fn [p] (= (mod p 2) 0)))]
  (for-each [p ps :index i] i))
```

Ein leerer Pool ergibt einen leeren Pool:

```fuga clean value=<_|_>
(for-each [p (pool Int :capacity 2 :domain :cpu)] (* p 2))
```

Hier sind die Plätze 0 und 2 belegt, mit 0 und 2. Der Körper läuft für diese beiden, `i` ist die Platznummer, und das Ergebnis ist an denselben Plätzen belegt (das Beispiel kam mit [[ADR-0080]] von [[COLL-16]]):

```fuga clean value=<0|_|20|_>
(let [ps (filter (pool Int :capacity 4 :domain :cpu :init (fn [i] i))
                 (fn [p] (= (mod p 2) 0)))]
  (for-each [p ps :index i] (+ p (* 9 i))))
```
