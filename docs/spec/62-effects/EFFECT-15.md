---
type: rule
id: EFFECT-15
title: "Die Wirkungen eines Operators"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "kein eigener Code: Ein Aufruf rechnet erst seine Argumente und dann den Körper des Operators ([[20-expressions]], [[DEFOP-02]]); was dabei an Wirkungen entsteht, legt der Tick in dieser Folge ab ([[TICK-01]])"
---
# EFFECT-15 Die Wirkungen eines Operators

> Die Wirkungen eines Operators stehen an der Stelle seines Aufrufs, nach denen seiner Argumente.

Aus P5 ([[ADR-0041]]), als Satz N11: "die Argumente eines Aufrufs vor den Wirkungen im Operator, und diese an der Stelle des Aufrufs in ihrer eigenen Textreihenfolge". Der Aufruf eines Operators, der eine Wirkung enthält, ist selbst eine ([[EFFECT-01]]); die Wirkungen im Operator stehen in der Folge des Ticks dort, wo er aufgerufen wird, nicht dort, wo er definiert ist.

In `(zeige (melde 1))` ist `(melde 1)` das Argument von `zeige`. Nach dem Satz meldet der Tick erst "melde", dann "zeige". Das Modell hält an `system` an (Kasten `builtin-targets` in [[62-effects]]):

```fuga clean open=builtin-targets
(defop melde [(x Int)] -> Int
  (emit (Warn "melde"))
  x)
(defop zeige [(x Int)] -> Unit
  (emit (Warn "zeige")))
(zeige (melde 1))
```

Mit Zahlen statt der Warnungen rechnet der Tick ohne den Prüfer diese Folge: erst die Wirkung von `melde` in Zeile 2, dann die von `zeige` in Zeile 5:

```pycon
>>> run_ticks(read('(defop melde [(x Int)] -> Int\n  (emit 1)\n  x)\n(defop zeige [(x Int)] -> Unit\n  (emit 2))\n(zeige (melde 1))'), 1)
[((), [('system', 1, 2), ('system', 2, 5)])]
```
