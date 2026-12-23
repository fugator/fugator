---
type: rule
id: ANIM-02
title: "`(Anim S)`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-02 `(Anim S)`

> Der Typ einer Animation nennt ihren Schlüssel: `(Anim S)`.

Satz N24a ([[ADR-0105]], F6), wie `(Curve S)` ([[DRAW-01]]). In einem Feld wie in einer Signatur; eine Animation aus `Wert` ist keine aus `Wuchs`:

```fuga clean value=()
(defrecord Wert (t Duration) (v Float))
(defrecord Spur (a (Anim Wert)) (name String))
(nothing)
```

```fuga finding=E-TYP-09@4
(defrecord Wert (t Duration) (v Float))
(defrecord Wuchs (t Duration) (scale Float))
(defop eins [(a (Anim Wert))] -> Int 1)
(eins (anim (list Wuchs)))
```

```fuga clean value=1
(defrecord Wert (t Duration) (v Float))
(defop eins [(a (Anim Wert))] -> Int 1)
(eins (anim (list Wert)))
```

## Modell

```python
WITH_ONE_TYPE.append(ANIM)
```
