---
type: rule
id: TYPE-03
title: "Zwei Gebräuche, zwei Typen"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell prüft keine Typen (Kasten `signatures` in [[20-expressions]])"
---
# TYPE-03 Zwei Gebräuche, zwei Typen

> Braucht ein Gebrauch einen Namen als `Float` und ein anderer als `Int`, ist das ein Fehler, der beide Stellen nennt.

Eine Folge von F1 B, bestätigt als Z13 ([[ADR-0036]]). Hier ist die Zelle von `a` nach [[PREV-08]] ein `Int`, also braucht `(+ (prev a 0) n)` in Zeile 2 `n` als `Int`; `(+ n 0.5)` in Zeile 3 braucht `n` als `Float`. Das ist ein Fehler, der die Zeilen 2 und 3 nennt. Das Modell hält an, wo sich ein `Int` und ein `Float` begegnen:

```fuga clean open=signatures
(let [n 2
      a (+ (prev a 0) n)
      b (+ n 0.5)]
  b)
```

Mit `(prev a 0.0)` ist die Zelle ein `Float`; beide Gebräuche brauchen `n` als `Float`, und `b` ist in jedem Tick 2.5. Das Modell kennt keine Typen, rechnet `n` als `Int` und hält an:

```fuga clean open=signatures
(let [n 2
      a (+ (prev a 0.0) n)
      b (+ n 0.5)]
  b)
```

Ein Zahlliteral ohne Punkt braucht keinen `Int` ([[NUM-08]]). In `(+ n 1)` legt der Gebrauch deshalb nichts fest; `n` ist wegen `(+ n 0.5)` ein `Float`, `a` ist 3.0 und `b` 2.5. Das ist kein Fehler:

```fuga clean open=signatures
(let [n 2
      a (+ n 1)
      b (+ n 0.5)]
  b)
```
