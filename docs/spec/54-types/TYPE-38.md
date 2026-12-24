---
type: rule
id: TYPE-38
title: "Sammlung statt Element, nur am Ausdruck selbst"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`expect`, `misplaced` und `mismatch` in [[54-types]]"
---
# TYPE-38 Sammlung statt Element, nur am Ausdruck selbst

> `E-TYP-06` und `E-TYP-07` gibt es nur, wo der Ausdruck selbst eine Sammlung statt eines Elements ist oder umgekehrt; zwei Sammlungen, deren Elemente nicht passen, und eine Sammlung, wo eine Funktion hingehört, sind `E-TYP-09`, außer die Stelle hat einen eigenen Code.

Satz K15 ([[ADR-0150]]), zu Issue #465 (Punkte 3 und 6). [[COLL-03]] und [[COLL-18]] geben die beiden Codes mit einem Vorschlag: `for-each` drumherum oder eine Liste daraus machen. Der Vorschlag hilft nur dem, der den Ausdruck selbst verwechselt hat. `[[1]]` ist an `append` eine Liste wie erwartet, nur eine von Listen:

```fuga finding=E-TYP-09@1
(append [1] [[1]])
```

```fuga finding=E-TYP-09@1
(append [[1]] [1])
```

```fuga finding=E-TYP-07@1
(append [1] 1)
```

```fuga finding=E-TYP-09@1
(if true [1] [[1]])
```

Einen eigenen Code hat etwa die Zelle eines `prev` ([[TYPE-24]]):

```fuga finding=E-TYP-05@1
(let [w [1]] (prev w [[1]]))
```

Es kommt nicht darauf an, wann der Prüfer den Typ der Elemente erfährt:

```fuga finding=E-TYP-09@2
(let [t 1]
  (if true [t] [[1]]))
```

```fuga finding=E-TYP-09@1
(append (fold [] [5] (fn [a b] [b])) [[1.0]])
```

In einer Liste ist jedes Element ein Ausdruck für sich, und dort hat einer eine Liste statt eines Elements:

```fuga finding=E-TYP-06@1
[1 [1]]
```

Eine Liste, wo eine Funktion hingehört, am Kopf eines Aufrufs und als Argument:

```fuga finding=E-TYP-09@1
(let [xs [1]] (xs 1))
```

```fuga finding=E-TYP-09@1
(filter [1] [2])
```
