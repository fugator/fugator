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
