---
type: rule
id: COLL-16
title: "Ein for-each über einen Pool"
status: decided
source: "kern 5.2 Nr. 4 (E11, F14)"
decisions:
  - "[[ADR-0052]]"
implementation: "`members` in [[EACH-05]] und `result_of` in [[EACH-03]]; kein `:key` und nie zwei Pools: [[COLL-19]] und [[COLL-20]]"
---
# COLL-16 Ein `for-each` über einen Pool

> Über einen Pool: über belegte Plätze, Ergebnis mit gleicher Belegung, `:index` ist die Platznummer, kein `:key`, nie über zwei Pools.

kern 5.2 Nr. 4, wörtlich ([[ADR-0052]], Z15). Hier sind die Plätze 0 und 2 belegt, mit 0 und 2. Der Körper läuft für diese beiden, `i` ist die Platznummer, und das Ergebnis ist an denselben Plätzen belegt:

```fuga clean value=<0|_|20|_>
(let [ps (filter (pool Int :capacity 4 :domain :cpu :init (fn [i] i))
                 (fn [p] (= (mod p 2) 0)))]
  (for-each [p ps :index i] (+ p (* 9 i))))
```

Der Schlüssel eines Elements ist sein Platz mit dessen Generation ([[EACH-14]]). Was `:key` und ein zweiter Pool sind, sagen [[COLL-19]] und [[COLL-20]].
