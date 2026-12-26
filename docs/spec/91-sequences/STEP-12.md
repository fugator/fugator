---
type: rule
id: STEP-12
title: "Warten auf etwas"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`came` in [[STEP-14]], `wait_on` in [[STEP-09]]"
---
# STEP-12 Warten auf etwas

> `(wait-for c)` endet in dem ersten Tick nach seinem Beginn, in dem `c` wahr oder ein `(Some x)` ist; gerechnet wird `c` ab dem Tick seines Beginns.

S12 des Pakets ([[ADR-0134]], P4, P12).

```fuga clean effects=-,-,-,1->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (wait-for (= n 3)) (send 1 -> p)))
```

Was im Tick seines Beginns wahr ist, zählt nicht:

```fuga clean effects=-,-,-,-
(let [n (+ (prev n -1) 1)]
  (sequence (wait-for (= n 0)) (send 1 -> p)))
```

```fuga clean effects=-,1->p,-,-
(let [n (+ (prev n -1) 1)]
  (sequence (wait-for (< n 9)) (send 1 -> p)))
```

Gerechnet wird `c` in diesem Tick trotzdem: Ein Zähler in `c` steht in Tick 0 bei 1 und in Tick 2 bei 3:

```fuga clean effects=-,-,1->p,-
(sequence
  (wait-for (= (let [h (+ (prev h 0) 1)] h) 3))
  (send 1 -> p))
```

Auf einen Trigger wartet man mit `(fired? t)`, auf ein Event eines Ports mit `count`. Hier meldet `a` in seinem Tick 2 den Schlag, und `main` liest ihn in Tick 3:

```fuga clean effects=-,-,-,1->p,-
(defisland a :tick 60 :out [(schlag (Events Int))]
  (let [k (+ (prev k 0) 1)]
    (when (= k 3) (send k -> schlag))))
(sequence
  (wait-for (> (count (port a schlag)) 0))
  (send 1 -> p))
```

Den Inhalt des Events gibt `(first (port q n))` (P12), denn `first` nimmt auch Events ([[COLL-74]]) und gibt eine `Option`:

```fuga clean effects=-,-,-,3->p,-
(defisland a :tick 60 :out [(schlag (Events Int))]
  (let [k (+ (prev k 0) 1)]
    (when (= k 3) (send k -> schlag))))
(sequence
  (let [x (wait-for (first (port a schlag)))]
    (send x -> p)))
```

Ein anderer Typ als `Bool` oder `Option` ist derselbe Fehler wie an der Bedingung eines `if`:

```fuga finding=E-TYP-09@1
(sequence (wait-for 1) (send 1 -> p))
```
