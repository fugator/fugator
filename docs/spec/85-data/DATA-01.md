---
type: rule
id: DATA-01
title: "Der Typ `Pair`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-01 Der Typ `Pair`

> `(Pair A B)` ist der Typ eines Paars aus einem Wert vom Typ `A` und einem vom Typ `B`.

Satz N23 zu P7 ([[ADR-0112]]). Der Typ nennt seine beiden Teile, wie `(List T)` seinen einen. Mehr als zwei Teile hat ein Record mit eigenen Namen.

```fuga clean value=1
(defop f [(p (Pair String Int))] -> Int p.second)
(f (pair "a" 1))
```

```fuga finding=E-TYP-09@2
(defop f [(p (Pair String Int))] -> Int p.second)
(f (pair 1 "a"))
```

Er gehört dem Programm, wenn das Programm ihn selbst definiert, wie jeder Name der Bibliothek ([[MOD-30]]):

```fuga clean value=2
(defrecord Pair (a Int))
(let [p (Pair :a 2)] p.a)
```

## Modell

```python
WITH_TWO_TYPES.append('Pair')
LIBRARY_NAMES.append('Pair')
```
