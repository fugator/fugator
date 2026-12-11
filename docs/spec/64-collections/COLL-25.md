---
type: rule
id: COLL-25
title: "Ist der Pool voll, verfallen die übrigen"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`filled` in [[COLL-24]]; die Warnung zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]])"
---
# COLL-25 Ist der Pool voll, verfallen die übrigen

> Ist der Pool voll, verfallen die übrigen, und die Runtime warnt.

Der fünfte Satz von Z9 ([[ADR-0052]]); „die übrigen“ sind die neuen Elemente, die keinen Platz mehr finden:

```fuga clean value=<5|6>
(append (pool Int :capacity 2 :domain :cpu) [5 6 7])
```

Hier kommt in jedem Tick ein Element dazu; vom zweiten Tick an ist der Pool voll:

```fuga clean value=1,2,2,2
(let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [1])]
  (count ps))
```

Die Warnung der Runtime zeigt das Modell nicht.
