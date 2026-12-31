---
type: rule
id: SCORE-27
title: "`record` vergleicht"
status: decided
decisions:
  - "[[ADR-0195]]"
diagnostic: E-TYP-12
implementation: "`score_signature` in [[SCORE-17]] verlangt `Eq`"
---
# SCORE-27 `record` vergleicht

> `record` vergleicht `x` mit `=`; gibt es das an seinem Typ nicht, ist es `E-TYP-12`.

Aus dem Dokument des Pakets ([[ADR-0195]]). Ein Enum hat es von selbst, wenn seine Teile es haben ([[IFACE-07]]), ein Record nach `derive`:

```fuga finding=E-TYP-12@2
(defrecord Look (hell Float))
(let [s (record (score Look) (seconds 1) (Look :hell 1.0))] (count (clips s)))
```

```fuga clean value=1
(defrecord Look (hell Float))
(derive Eq Look)
(let [s (record (score Look) (seconds 1) (Look :hell 1.0))] (count (clips s)))
```
