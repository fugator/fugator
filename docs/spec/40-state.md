---
type: chapter
title: "Zustand"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
---
# Zustand: `prev`

## Die Form

![[PREV-01]]

> [!missing] rewrites
> `(prev x start :reset c)` und die anderen Umschreibungen aus kern 1.2 außer `when` ([[EFFECT-18]]) löst das Modell noch nicht auf.

```fuga open=rewrites
(let [a 1]
  (prev a 0 :reset true))
```

```fuga open=rewrites
(let [a 1]
  (prev a 0 1))
```

![[REWRITE-01]]

## Die Zelle

Was ein `prev` gibt, ist gespeichert. Was sich an einem Wert dabei ändert, sagen spätere Kapitel ([[COLL-08]]):

```python
STORING = []      # functions(value) -> the value as a prev gives it back, stored (chapter 64)
```

![[PREV-02]]

![[PREV-03]]

![[PREV-04]]

![[PREV-05]]

## Der Startwert

![[PREV-06]]

![[PREV-09]]

![[PREV-10]]

![[PREV-07]]

![[PREV-08]]

![[NR-11]]

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
(prev x {})
(prev y {})
(prev {} {})
```
