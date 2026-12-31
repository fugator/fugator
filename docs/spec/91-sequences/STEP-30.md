---
type: rule
id: STEP-30
title: "Ein Weg ohne Wert"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`go` und `eval_sequence` in [[91-sequences]]"
---
# STEP-30 Ein Weg ohne Wert

> Hat eine Bedingung, ein Gegenstand oder der Ausdruck einer Bindung, an dem der Ablauf ankommt, keinen Wert, bleibt er dort und fragt im nächsten Tick wieder; einen Wert hat ein Ablauf in diesen Ticks nur, wenn er vom Typ `Unit` ist.

S30 des Pakets ([[ADR-0134]], P10). In Tick 0 hat ein Sensor noch nichts gemeldet; der Ablauf steht vor dem `if`, fragt in Tick 1 wieder und sendet in Tick 4. Er ist vom Typ `Unit` und hat in jedem Tick einen Wert:

```fuga clean value=(),(),(),(),(),() effects=-,-,-,-,1->p,- unfinished=3
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (< (if (= n 0) _ 1) 2)
      (do (wait 0.05) (send 1 -> p))
      (nothing))))
```

Was dahinter wartet, zählt genau von dem Tick an, in dem die Bedingung ihren Wert hat:

```pycon
>>> trees = read('(sequence (when true (wait 1.0)))')
>>> wert, cells, wirkungen = tick(trees, {((0,), PLACE): RUNNING_ON, ((0, 1, 1), BEFORE): BEFORE})
>>> cells[((0, 1, 2), STANDS)]
0
```

Ist der Ablauf von einem anderen Typ, hat er keinen Wert, solange er vor dem `if` steht; hier fehlt der Bedingung in den ersten zwei Ticks der Wert, weil sie scheitert:

```fuga finding=W-HINWEIS-30@3 value=_,_,7,7,7,7
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (< (if (< n 2) (raise "still") 1) 2)
      (stay 7)
      (stay 8))))
```

Ebenso vor einem `match` und vor einem `let`, dessen Name noch keinen Wert hat. Was er vorher tat, wiederholt er nicht:

```fuga finding=W-HINWEIS-30@4 effects=1->p,-,2->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (send 1 -> p)
    (match (if (< n 2) (raise "still") (Some 2))
      ((Some x) (do (send x -> p) (wait 1.0)))
      ((None) (nothing)))))
```

```fuga finding=W-HINWEIS-30@4 effects=1->p,-,3->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (send 1 -> p)
    (let [x (if (< n 2) (raise "still") 3)]
      (send x -> p)
      (wait 1.0))))
```

Fehlt einem `match` der Zweig, steht dort ein Loch ([[MATCH-07]]), und der Ablauf wartet, bis der Gegenstand auf einen fällt, den es gibt:

```fuga clean effects=-,-,-,4->p;9->p,- unfinished=4
(defenum Art (Kurz) (Lang))
(let [n (+ (prev n 0) 1)]
  (sequence
    (match (if (< n 3) (Lang) (Kurz))
      ((Kurz) (do (wait 0.02) (send n -> p))))
    (send 9 -> p)))
```

Ist der Wert da, geht er weiter:

```fuga clean effects=-,-,-,1->p
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (< (if (= n 0) 1 1) 2)
      (do (wait 0.05) (send 1 -> p))
      (nothing))))
```

Er kommt in dem Tick an, in dem der Wert da ist, und nicht davor: Die 25 ms zählen ab Tick 1 und enden in Tick 3 ([[STEP-10]]).

```fuga clean effects=-,-,-,1->p,- unfinished=2
(let [n (+ (prev n -1) 1)]
  (sequence (when (< (if (= n 0) _ 1) 2) (wait 0.025)) (send 1 -> p)))
```

Ein Loch kann noch ein Schritt werden, der wartet ([[STEP-05]]). Steht eines hinter einem Namen, bleibt der Ablauf auch dann dort, wenn niemand den Namen braucht; ginge er weiter, liefe dieses `repeat` in einem Tick ohne Ende:

```fuga clean value=_,_,_ effects=-,-,- unfinished=1
(sequence (repeat (let [x _] (send 1 -> p))))
```

Steht eines in einem Zweig, wartet er davor auf die Bedingung, auch wo sie nicht wegen des Lochs keinen Wert hat:

```fuga finding=W-HINWEIS-30@3 effects=-,-,1->p,- unfinished=3
(let [n (+ (prev n -1) 1)]
  (sequence
    (when (< (if (< n 2) (raise "still") 1) 0) _)
    (send 1 -> p)))
```

```fuga finding=W-HINWEIS-30@2 effects=-,-,- unfinished=2,2
(let [n (+ (prev n -1) 1)]
  (sequence (repeat (if (< (if (< n 1) (raise "still") 1) 2) _ _))))
```
