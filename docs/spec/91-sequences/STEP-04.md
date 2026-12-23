---
type: rule
id: STEP-04
title: "Zustand seines Kontexts"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`eval_sequence` und `CELLS` in [[91-sequences]]"
---
# STEP-04 Zustand seines Kontexts

> Ein Ablauf ist Zustand seines Kontexts; in dem Tick, in dem dieser Zustand beginnt, beginnt der Ablauf beim ersten Schritt.

S4 des Pakets ([[ADR-0134]], Karte 4). Er beginnt mit dem Programm:

```fuga clean effects=1->p,-,-,2->p,-
(sequence (send 1 -> p) (wait 0.05) (send 2 -> p))
```

Weil er Zustand ist, bricht ihn ein `(reset-when c …)` ab, und er steht wieder an seinem Anfang ([[RESET-02]]); das war Karte 4:

```fuga clean effects=1->p,-,1->p,-,-,2->p
(let [n (+ (prev n -1) 1)]
  (reset-when (= n 2)
    (sequence (send 1 -> p) (wait 0.05) (send 2 -> p))))
```

In einem Zweig, der nicht läuft, macht er Pause wie jeder Zustand ([[PREV-03]]), und seine Zeit mit ihm (Z2):

```fuga clean effects=1->p,-,-,-,-,2->p
(let [n (+ (prev n -1) 1)]
  (if (or (< n 2) (> n 3))
    (sequence (send 1 -> p) (wait 0.05) (send 2 -> p))
    (nothing)))
```

Je Element eines `for-each` läuft ein eigener, und er endet mit dem Element (Z3, [[EACH-16]]); hier fehlt die 1 in den Ticks 2 und 3:

```fuga clean effects=1->p;2->p,-,-,20->p,1->p,-,-,10->p
(let [n (+ (prev n -1) 1)]
  (for-each [x (if (or (< n 2) (> n 3)) [1 2] [2]) :key x]
    (do (sequence (send x -> p) (wait 0.05) (send (* 10 x) -> p)) 0)))
```

Wo kein Zustand sein darf, ist auch kein Ablauf (Z7):

```fuga finding=E-REIN-01@1
(let [f (fn [] (sequence (wait 1.0)))] (f))
```

```fuga finding=E-REIN-05@1
(let [x (prev x (do (sequence (wait 1.0)) 1))] x)
```

Ein Neustart ohne `:resume` beginnt ihn von vorn ([[STORE-21]]), mit `:resume true` geht er am selben Schritt mit derselben Restzeit weiter ([[STORE-23]], Z4):

```fuga clean effects=1->p,-,1->p,-,-,2->p
(sequence (send 1 -> p) (wait 0.05) (send 2 -> p))
;; === restart 2
```

```fuga clean value=0,1,1,0,2,2,2
(defisland a :tick 60 :resume true
  :out [(o Int :init 0)]
  (sequence (send 1 -> o) (wait 0.05) (send 2 -> o)))
(port a o)
;; === restart 3
```

In einem `every-when` rechnet er nur in dessen Läufen, mit der Zeit, die seit dem letzten verging ([[EVERY-06]], Z8):

```fuga clean effects=1->p,-,-,2->p,-,-,3->p
(let [n (+ (prev n -1) 1)]
  (every-when (= (mod n 3) 0)
    (sequence (send 1 -> p) (wait 0.05) (send 2 -> p) (wait 0.05) (send 3 -> p))))
```
