---
type: rule
id: EACH-26
title: "Ohne :key ist der Index der Schlüssel"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus `key_of` in [[EACH-25]]"
---
# EACH-26 Ohne `:key` ist der Index der Schlüssel

> Ohne `:key` ist der Index der Schlüssel.

Der erste Satz von Z2 ([[ADR-0052]]). Ein `prev` auf den Binder liest, was im vorigen Lauf am selben Index stand:

```fuga clean value=[0|0],[1|2],[2|3]
(let [t (+ (prev t -1) 1)]
  (for-each [x [(+ t 1) (+ t 2)]]
    (prev x 0)))
```

Über einen Pool ist der Index die Platznummer, und der Schlüssel ist der Platz mit seiner Generation ([[COLL-16]]). Hier füllt `append` in jedem Tick einen Platz; ist der Pool voll, ersetzt das neue Element das älteste ([[COLL-26]]), und sein Zähler beginnt neu:

```fuga clean value=<1|_>,<2|1>,<1|2>,<2|1>
(let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring)) [1])]
  (for-each [p ps]
    (let [n (+ (prev n 0) 1)] n)))
```

Wann `check` ohne `:key` warnt, sagt [[COLL-57]].
