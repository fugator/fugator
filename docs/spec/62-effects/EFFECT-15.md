---
type: rule
id: EFFECT-15
title: "Die Wirkungen eines Operators"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt keine Wirkung (Kasten `library` in [[20-expressions]]), und ein Beispiel hält ihre Folge noch nicht fest (Kasten `effect-sequence` in [[62-effects]])"
---
# EFFECT-15 Die Wirkungen eines Operators

> Die Wirkungen eines Operators stehen an der Stelle seines Aufrufs, nach denen seiner Argumente.

Aus P5 ([[ADR-0041]]), als Satz N11: "die Argumente eines Aufrufs vor den Wirkungen im Operator, und diese an der Stelle des Aufrufs in ihrer eigenen Textreihenfolge". Der Aufruf eines Operators, der eine Wirkung enthält, ist selbst eine ([[EFFECT-01]]); die Wirkungen im Operator stehen in der Folge des Ticks dort, wo er aufgerufen wird, nicht dort, wo er definiert ist.

In `(zeige (melde 1))` ist `(melde 1)` das Argument von `zeige`. Nach dem Satz meldet der Tick erst "melde", dann "zeige". Das Modell hält heute an den beiden `defop` an (Kasten `definitions` in [[52-defop]]):

```fuga clean open=library
(defop melde [(x Int)] -> Int
  (emit (Warn "melde"))
  x)
(defop zeige [(x Int)] -> Unit
  (emit (Warn "zeige")))
(zeige (melde 1))
```
