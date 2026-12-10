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

Aus F1, Antwort A ([[ADR-0041]]), als Satz N1. [[LET-05]] sagt von den Ausdrücken vor dem letzten, sie "sind Wirkungen und haben den Typ `Unit`"; dieser Satz macht den Typ zu einer Regel, die der Prüfer durchsetzt. Es kommt auf den Typ an und nicht darauf, ob ein Ausdruck eine Wirkung ist: Ein Aufruf, der eine Wirkung ist und kein `Unit` liefert, ist dort ein Fehler (das letzte Beispiel unten), und `(nothing)` hat den Typ `Unit` und darf dort stehen ([[EFFECT-03]]). Wer etwas rechnet und wegwirft, bekommt einen Fehler. Das gilt für jeden Körper, auch für die Ausdrücke von `main` ([[TICK-06]]). Den Code des Fehlers vergibt der Bau.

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

`(send a -> p)` hat den Typ `Unit` und darf deshalb vor dem letzten Ausdruck stehen. Den Typ von `send` nennt kein Satz, aber entschiedener Text setzt ihn voraus: Nach der Karte zu F2 geht `(when neu (for-each [x xs] (send x -> p)))`, und das geht nur, wenn `(send x -> p)` den Typ `Unit` hat ([[EFFECT-05]]). Nach dem Satz sendet das Programm in jedem Tick 2 an `p`, und sein Wert ist 2; das Modell hält heute an `send` an:

```fuga clean open=library
(let [a 2]
  (send a -> p)
  a)
```

Ein Aufruf von `melde` ist eine Wirkung, weil `melde` ein `emit` enthält ([[EFFECT-01]]), liefert aber ein `Int`. Nach dem Satz ist er vor dem letzten Ausdruck ein Fehler in Zeile 5, obwohl er eine Wirkung ist. Das Modell hält heute am `defop` (Kasten `definitions` in [[52-defop]]) und am Aufruf von `melde` an:

```fuga clean open=library
(defop melde [(x Int)] -> Int
  (emit (Warn "melde"))
  x)
(let [a 2]
  (melde 1)
  a)
```
