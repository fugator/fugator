---
type: chapter
title: "reset-when"
status: draft
date: 2026-12-09
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[40-state]]"
---
# `reset-when`

`reset-when` lässt Zustand neu beginnen. Was ein `prev` danach liest, sagt [[PREV-01]]: beim ersten Mal und nach einem Reset den Startwert. Dieses Kapitel sagt, wann ein Reset geschieht und welchen Zustand er trifft.

Die Umschreibungen `:on-enter :reset` und `:inactive :reset` aus kern 1.2 stehen für `(reset-when (entered?) k)`. Sie bleiben beim Kasten `rewrites` in [[40-state]]; `(entered?)` kommt mit seinem eigenen Kapitel.

## Die Form

![[RESET-01]]

## Neubeginn

![[RESET-02]]

> [!missing] operator-state
> Zustand in aufgerufenen Operatoren. Das Modell kennt kein `defop` und nur die sechs Operatoren aus [[20-expressions]], alle ohne Zustand. Den Aufruf eines anderen Operators beurteilt es schon heute nicht (`library`).

```fuga clean open=library
(reset-when true (smooth 3))
```

> [!missing] element-state
> Zustand in den Instanzen eines `for-each`. Das Modell kennt `for-each` noch nicht.

```fuga clean open=library
(reset-when true (for-each [p ps] p))
```

> [!missing] native-state
> Zustand in nativen Operatoren, über ihre Schnittstelle (kern 4.1 Nr. 9: anlegen, zurücksetzen, freigeben, Snapshot, wiederherstellen). Das Modell kennt keinen nativen Operator.

```fuga clean open=library
(reset-when true (delay 1 3))
```

## Der Körper läuft immer

![[RESET-03]]

## Was zum Körper gehört

![[NR-17]]

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
(reset-when {} {})
```
