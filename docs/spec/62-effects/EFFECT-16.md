---
type: rule
id: EFFECT-16
title: "Wirkungen im Körper eines for-each"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "folgt aus dem Gerüst: Das Modell rechnet den Körper eines `for-each` für ein Element nach dem anderen ([[EACH-05]]) und legt jede Wirkung ab, sobald es sie rechnet ([[TICK-01]])"
---
# EFFECT-16 Wirkungen im Körper eines `for-each`

> Die Wirkungen im Körper eines `for-each` folgen der Reihenfolge seiner Elemente.

Aus P5 ([[ADR-0041]]), als Satz N12: "die Elemente eines `for-each` in der Reihenfolge der Sammlung, bei Maps in der Reihenfolge, die NM festlegt". Welche Reihenfolge die Einträge einer Map haben, ist offen (NM, N31.5).

Nach dem Satz sendet der Tick 1, 2 und 3 an `p`, in dieser Folge. Das Modell hält am Ziel `p` an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(for-each [x [1 2 3]]
  (send x -> p))
```

Rechnet man den Tick ohne den Prüfer, liegen die Wirkungen in der Folge der Elemente, hier 3, 1 und 2, und der `for-each` hat den Wert `()` ([[EFFECT-05]]):

```pycon
>>> run_ticks(read('(for-each [x [3 1 2]]\n  (send x -> p))'), 1)
[((), [('p', 3, 2), ('p', 1, 2), ('p', 2, 2)])]
```

Der Körper läuft für jedes Element einmal, Ausdruck für Ausdruck ([[EACH-02]], [[LET-05]]). Mit zwei Wirkungen je Element liegen darum erst die beiden des ersten Elements, dann die des zweiten:

```pycon
>>> run_ticks(read('(for-each [x [1 2]]\n  (send x -> p)\n  (send (* x 10) -> q))'), 1)
[((), [('p', 1, 2), ('q', 10, 3), ('p', 2, 2), ('q', 20, 3)])]
```
