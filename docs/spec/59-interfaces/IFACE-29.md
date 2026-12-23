---
type: rule
id: IFACE-29
title: "Ein Feld ohne das Interface"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-TYP-12
implementation: "`declare_derives` in [[59-interfaces]]"
---
# IFACE-29 Ein Feld ohne das Interface

> Hat ein Feld oder ein Payload das Interface nicht, ist das `derive` `E-TYP-12`.

Satz N60 zu P12, W3 und W4 ([[ADR-0112]]), wie [[IFACE-14]] es für `Eq` sagt.

```fuga finding=E-TYP-12@2
(defrecord L (x Float) (n Int))
(derive Lerp L)
```

```fuga finding=E-TYP-12@2
(defrecord L (x Float) (an Bool))
(derive Ord L)
```

```fuga finding=E-TYP-12@3
(defrecord K (n Int))
(defenum F (A K) (B))
(derive Ord F)
```

```fuga finding=E-TYP-12@3
(defrecord K (n Int))
(defenum F (A K) (B))
(derive Eq F)
```

```fuga clean value=true
(defrecord K (n Int))
(defenum F (A K) (B))
(derive Ord K)
(derive Ord F)
(< (A (K :n 1)) (A (K :n 2)))
```
