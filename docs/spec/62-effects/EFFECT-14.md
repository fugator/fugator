---
type: rule
id: EFFECT-14
title: "Die Folge der Wirkungen eines Ticks"
status: decided
decisions:
  - "[[ADR-0041]]"
implementation: "kein eigener Code: Das Modell rechnet in Textreihenfolge, die Bindungen eines `let` vor seinem Körper ([[LET-05]]), die Bedingung vor dem Zweig ([[IF-02]], [[EFFECT-18]]), und legt jede Wirkung ab, sobald es sie rechnet ([[62-effects]], [[TICK-01]])"
---
# EFFECT-14 Die Folge der Wirkungen eines Ticks

> Die Wirkungen eines Ticks folgen ihrer Stelle im Text des umgeschriebenen Programms, gleich in welcher Reihenfolge gerechnet wird.

Aus P5 ([[ADR-0041]]), als Satz N10. K4 sagt von den Wirkungen eines Körpers: "sie geschehen in Textreihenfolge" ([[ADR-0003]]); die Einzelheiten gab kern 2 Nr. 12 an NG. Gemeint ist der Text nach den Umschreibungen (kern 1.2, K2), in dem `when` und `do` als die Formen stehen, für die sie stehen. Die Bindungen eines `let` kommen vor seinem Körper, jede an ihrer Stelle, und die Bedingung einer Form vor ihrem Zweig. In welcher Reihenfolge gerechnet wird, ändert an der Folge nichts: Die Wirkungen sind Daten, die der Tick zurückgibt (N1). In einem Ablauf ist die Stelle die, an der er in diesem Tick ankommt; bei einem `repeat` kommt darum in einem Tick auch das, was weiter vorn steht, nach dem, was hinten steht ([[STEP-32]]).

Nach dem Satz sendet der Tick erst 1, dann 2 an `p` und dann die Warnung an `system`: die Bindung an `_` vor dem Körper ([[EFFECT-08]]), im Körper der Reihe nach. `p` ist ein Ausgang von `main` ([[PORT-32]]). Das Modell kennt `Warn` nicht (Kasten `library` in [[20-expressions]]) und hält an `system` an (Kästen `emit-hint` und `builtin-targets` in [[62-effects]]); die Bindung an `_` liest es, denn `_` bindet nichts ([[LET-09]]):

```fuga clean open=library
(defop warne [(text String)] -> Unit
  (emit (Warn text)))
(let [_ (send 1 -> p)]
  (send 2 -> p)
  (warne "x"))
```

Mit einem `warne`, das eine Zahl meldet, rechnet der Tick ohne den Prüfer diese Folge:

```pycon
>>> run_ticks(read('(defop warne [(x Int)] -> Unit\n  (emit x))\n(let [_ (send 1 -> p)]\n  (send 2 -> p)\n  (warne 3))'), 1)
[((), [('p', 1, 3), ('p', 2, 4), ('system', 3, 2)])]
```
