---
type: rule
id: NUM-06
title: "Float, wo ein Int erwartet wird"
status: proposed
decisions:
  - "[[ADR-0017]]"
implementation: "one_kind in NUM-05; ohne Typen sieht das Modell nicht, welcher der beiden Werte erwartet war"
---
# NUM-06 `Float`, wo ein `Int` erwartet wird

> Ein `Float`, wo ein `Int` erwartet wird, ist ein Fehler.

Hier liest `(prev a 0)` die Zelle von `a`: Ihr Startwert ist 0, ihr Wert 1.5. Die 0 wird kein `Float`, weil `a` einer ist: Den Typ der Zelle bestimmt der Startwert allein, und als Startwert ist die 0 ein `Int` ([[PREV-07]], [[PREV-08]]). Das Programm ist ein Fehler; ob nach diesem Satz, weil an `a` der Typ der Zelle erwartet wird, fragt [[NR-45]]. Das Modell hält schon im ersten Tick an, gleich ob die Zelle vor oder nach dem Lesen geschrieben wird:

```fuga clean open=signatures ticks=1
(let [a 1.5
      b (prev a 0)]
  b)
```

```fuga clean open=signatures ticks=1
(let [b (prev a 0)
      a 1.5]
  b)
```

Was das `prev` gelesen hat, zählt auch, wenn der Zustand in diesem Tick neu beginnt:

```fuga clean open=signatures ticks=1
(reset-when true
  (let [a 1.5
        b (prev a 0)]
    b))
```
