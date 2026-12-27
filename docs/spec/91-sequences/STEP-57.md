---
type: rule
id: STEP-57
title: "Ein Warteschritt ohne Wert"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`waited` in [[STEP-09]]"
---
# STEP-57 Ein Warteschritt ohne Wert

> Fehlt in einem Tick der Wert von `c` oder die Zeit eines Warteschritts, endet er in diesem Tick dadurch nicht.

Aus dem Bau des Pakets Löcher und Fehler ([[ADR-0125]]); [[STEP-30]] sagt es nur für das, was der Ablauf bei der Ankunft rechnet. Hier fehlt `c` in den ersten drei Ticks der Wert:

```fuga clean effects=-,-,-,-,1->p,- unfinished=2
(let [n (+ (prev n -1) 1)]
  (sequence (wait-for (if (< n 3) _ (> n 3))) (send 1 -> p)))
```

Fehlt die Zeit, läuft sie trotzdem seit dem Beginn des Schritts; ist sie in Tick 4 da, ist sie längst um:

```fuga clean effects=-,-,-,-,1->p,- unfinished=2
(let [n (+ (prev n -1) 1)]
  (sequence (wait (if (< n 4) _ 0.05)) (send 1 -> p)))
```

Fehlt nur eins von beiden, kann das andere ihn beenden, hier die Zeit und dann `c`:

```fuga clean value=7,7,7,8,8 unfinished=1
(sequence (stay 7 :until _ :for 0.05) (stay 8))
```

```fuga clean value=7,7,8,8,8 unfinished=2
(let [n (+ (prev n -1) 1)]
  (sequence (stay 7 :until (= n 2) :for _) (stay 8)))
```

Ist `c` ein `(Option T)`, gilt dasselbe:

```fuga finding=W-HINWEIS-30@2 effects=-,-,-,3->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (let [x (wait-for (if (< n 3) (raise "still") (Some n)))] (send x -> p))))
```

Fehlt dem Wert hinter `stay` etwas, ist das der Wert des Ablaufs in diesem Tick ([[STEP-16]]), und der Schritt endet, wann er will:

```fuga clean value=0,_,2,8,8
(let [n (+ (prev n -1) 1)]
  (sequence (stay (if (= n 1) (raise "x") n) :until (= n 3)) (stay 8)))
```

Läuft die Zeit ab, während eine `Option` fehlt, ist die Antwort `(None)` ([[STEP-14]]):

```fuga clean effects=-,0->p,- unfinished=3
(let [n (+ (prev n -1) 1)]
  (sequence
    (match (wait-for (if (< n 9) _ (Some 7)) :timeout 0.02)
      ((Some x) (send x -> p))
      ((None) (send 0 -> p)))))
```

Ist `c` selbst ein Loch, sagt der Gebrauch der Antwort, ob sie ein `Bool` oder eine `Option` ist, auch über einen Namen ([[TYPE-02]]):

```fuga clean effects=-,2->p,- unfinished=1
(sequence (if (wait-for _ :timeout 0.02) (send 1 -> p) (send 2 -> p)))
```

```fuga clean effects=-,0->p,- unfinished=2
(sequence
  (let [e (wait-for _ :timeout 0.02)]
    (match e
      ((Some x) (send x -> p))
      ((None) (send 0 -> p)))))
```

Auch `or-else` und `and-then` sagen es: Sie nehmen eine `Option` oder ein `Result` ([[FAIL-31]], [[FAIL-32]]), und ein `Result` ist die Antwort nie ([[STEP-14]]):

```fuga clean effects=-,3->p,- unfinished=2
(sequence
  (let [e (wait-for _ :timeout 0.02)]
    (send (or-else e 3) -> p)))
```

```fuga clean effects=-,(None)->p,- unfinished=2
(sequence
  (let [e (wait-for _ :timeout 0.02)]
    (send (and-then e (fn [x] (Some 2))) -> p)))
```

Ebenso sagt es ein `prev`, das mit der Antwort beginnt, denn seine Zelle hat ihren Typ ([[PREV-07]]):

```fuga clean effects=-,3->p,- unfinished=2
(sequence
  (let [e (wait-for _ :timeout 0.02)]
    (send (or-else (prev e e) 3) -> p)))
```

```fuga clean effects=-,0->p,- unfinished=2
(sequence
  (let [e (wait-for _ :timeout 0.02)]
    (match (prev e e)
      ((Some x) (send x -> p))
      ((None) (send 0 -> p)))))
```

```fuga clean effects=-,(None)->p,- unfinished=2
(sequence
  (let [e (wait-for _ :timeout 0.02)]
    (send (if true (prev e e) (Some 1)) -> p)))
```

Und mit Frist hat die Antwort den Typ von `c`, also sagt es auch, was `c` sonst noch nimmt:

```fuga clean effects=-,(None)->p,- unfinished=1
(let [c _
      d (or-else c 1)]
  (sequence
    (let [x (wait-for c :timeout 0.02)]
      (send x -> p))))
```

Eine Zahl ist sie nie, und der Fehler steht, wo er mit einem passenden `c` stünde ([[TYPE-35]]):

```fuga finding=E-TYP-09@4 unfinished=2
(sequence
  (let [x (wait-for _ :timeout 0.02)]
    (do (send x -> p)
        (send 1 -> p))))
```

Nimmt niemand die Antwort, ist das ein Fehler, was auch im Loch steht, denn `Unit` ist sie nie ([[TYPE-35]]):

```fuga finding=E-TYP-08@1 unfinished=1
(sequence (stay 1 :until _ :timeout 0.02) (stay 2))
```
