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

Was kern 4.3 außerdem nennt, erreicht das Modell noch nicht, weil ihm die Formen dafür fehlen. Es hält vorher an, meist bei `library`, und das Wort eines Kastens steht deshalb noch in keinem Code. Jedes Beispiel ändert sein Urteil, sobald seine Form ins Modell kommt; dann ist sein Kasten aufzulösen.

> [!missing] operator-state
> Zustand in aufgerufenen Operatoren. Das Modell kennt kein `defop` und nur die sechs Operatoren aus [[20-expressions]], alle ohne Zustand. Den Aufruf eines anderen Operators beurteilt es schon heute nicht (`library`). Das Beispiel hält noch früher an: Ein `defop` steht auf oberster Ebene und ist dort für das Modell ein zweiter Ausdruck, also eine Wirkung ([[TICK-01]], `effects`).

```fuga clean open=effects
(defop counter [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(reset-when true (counter))
```

> [!missing] element-state
> Zustand in den Instanzen eines `for-each`. Das Modell kennt `for-each` noch nicht.

```fuga clean open=library
(reset-when true
  (for-each [p [1 2 3]]
    (let [n (+ (prev n 0) p)] n)))
```

> [!missing] native-state
> Zustand in nativen Operatoren, über ihre Schnittstelle (kern 4.1 Nr. 9: anlegen, zurücksetzen, freigeben, Snapshot, wiederherstellen). Das Modell kennt keinen nativen Operator.

```fuga clean open=library
(reset-when true (delay 1 3))
```

> [!missing] run-state
> Ein `every-when` im Körper. E14 sagt dazu: „Der Lauf-Zustand gehört zum umgebenden Kontext; `reset-when` außen lässt den Körper im nächsten Tick laufen.“ Weder kern 4.3 noch kern 7 Nr. 9 nehmen den Satz auf. Das Modell kennt `every-when` noch nicht; wer es hineinbringt, nimmt diesen Fall auf, als Regel oder als Frage.

```fuga clean open=library
(reset-when true (every-when true 1))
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
