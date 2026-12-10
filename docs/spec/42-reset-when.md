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

Die Umschreibungen `:on-enter :reset` und `:inactive :reset` aus kern 1.2 stehen für `(reset-when (entered?) k)`. Sie bleiben beim Kasten `rewrites` in [[40-state]]; die ausgeschriebene Form rechnet das Modell ([[46-entered]]).

## Die Form

![[RESET-01]]

## Neubeginn

![[RESET-02]]

Was kern 4.3 außerdem nennt, erreicht das Modell noch nicht, weil ihm die Formen dafür fehlen. Es hält vorher an, meist bei `library`, und das Wort eines Kastens steht deshalb noch in keinem Code. Jedes Beispiel ändert sein Urteil, sobald seine Form ins Modell kommt; dann ist sein Kasten aufzulösen.

> [!missing] operator-state
> Zustand in aufgerufenen Operatoren. Das Modell kennt nur die sechs Operatoren aus [[20-expressions]], alle ohne Zustand. Den Aufruf eines anderen Operators beurteilt es schon heute nicht (`library`), und an jedem `defop` hält der Prüfer an ([[52-defop]]).

```fuga clean open=library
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

### Ein `every-when` im Körper

Ein `every-when` im Körper hat Lauf-Zustand ([[EVERY-03]]). Im Tick des Resets ist seine Aktivierung die erste, und sein Körper läuft ([[EVERY-06]]). Hier löst der Reset im zweiten Tick aus, und der Körper läuft dort, obwohl `c` nie wahr ist:

```fuga clean value=1,2,2
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 2)
    (every-when false t)))
```

## Der Körper läuft immer

![[RESET-03]]

## Was zum Körper gehört

![[RESET-04]]

![[NR-17]]

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
(reset-when {} {})
```
