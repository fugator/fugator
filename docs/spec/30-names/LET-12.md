---
type: rule
id: LET-12
title: "Vor dem letzten Ausdruck nur Unit"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt keinen Typ `Unit` und hält an einem Körper mit mehr als einem Ausdruck an (Kasten `effects` in [[30-names]])"
---
# LET-12 Vor dem letzten Ausdruck nur `Unit`

> Hat ein Ausdruck vor dem letzten eines Körpers nicht den Typ `Unit`, ist das ein Fehler.

Aus F1, Antwort A ([[ADR-0041]]), als Satz N1. [[LET-05]] sagt von den Ausdrücken vor dem letzten, sie "sind Wirkungen und haben den Typ `Unit`"; dieser Satz macht daraus eine Regel, die der Prüfer durchsetzt. Wer etwas rechnet und wegwirft, bekommt einen Fehler. Das gilt für jeden Körper, auch für die Ausdrücke von `main` ([[TICK-06]]). Den Code des Fehlers vergibt der Bau.

Das erste `a` ist ein `Int` vor dem letzten Ausdruck. Nach dem Satz ist das ein Fehler in Zeile 2; das Modell hält heute am Körper mit zwei Ausdrücken an:

```fuga clean open=effects
(let [a 2]
  a
  a)
```

Ohne das erste `a` hat der Körper einen Ausdruck, und der Wert ist 2:

```fuga clean value=2,2,2
(let [a 2]
  a)
```

Eine Wirkung vor dem letzten Ausdruck hat den Typ `Unit` und ist erlaubt ([[EFFECT-01]]). Nach dem Satz sendet das Programm in jedem Tick 2 an `p`, und sein Wert ist 2; das Modell hält heute an `send` an:

```fuga clean open=library
(let [a 2]
  (send a -> p)
  a)
```
