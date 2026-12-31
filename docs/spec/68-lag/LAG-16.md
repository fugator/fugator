---
type: rule
id: LAG-16
title: "Was übrig bleibt"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`dt` und `owed` am Tick eines `states` ([[94-states]]) und die Zelle `OWED` eines Schritts in [[STEP-09]]"
---
# LAG-16 Was übrig bleibt

> Was nach einem Wechsel oder einem Schritt von einer Lücke übrig ist, zählt in den nächsten Ticks weiter, bis es verbraucht ist.

Satz Z3 ([[ADR-0181]], Karte 2: „A: Wo sie ohne den Hänger wäre“). In einem Tick wechselt ein `states` höchstens einmal ([[STATES-11]]). Ein Ablauf aus Zuständen zu je 0,5 Sekunden ist nach dem Hänger von zwei Sekunden in Tick 121 im zweiten, in 122 im dritten, in 123 im vierten und in 124 im fünften; dort ist er eine Fünfzehntelsekunde alt, und der sechste kommt in Tick 150, pünktlich bei 2,5 Sekunden:

```fuga clean value=1,2,3,4,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,6
(defenum Z (A) (B) (C) (D) (E) (F))
(match (states (A) ((A) (to (B) :after 0.5)) ((B) (to (C) :after 0.5)) ((C) (to (D) :after 0.5))
                   ((D) (to (E) :after 0.5)) ((E) (to (F) :after 0.5)))
  ((A) 1) ((B) 2) ((C) 3) ((D) 4) ((E) 5) ((F) 6))
;; @ 2 :stands 2.0
```

Ein Ablauf aus Schritten sendet in denselben Ticks: 0, 121, 122, 123, 124 und 150. So geht jeder Befehl der versäumten Schritte hinaus, in seiner Reihenfolge:

```fuga clean effects=1->p,1->p,1->p,1->p,1->p,-,-,-,-,-,-,-,-,-,-,-,-,-,-,-,-,-,-,-,-,-,-,-,-,-,1->p
(sequence (repeat (send 1 -> p) (wait 0.5)))
;; @ 2 :stands 2.0
```

[[STATES-15]] und [[STEP-10]] begrenzen das Nachholen auf „höchstens ein `tick-dt` vor dem Tick“. Das bleibt ohne Lücke so. Bleibt der Ablauf auch nur einen Tick lang stehen, wo er ist, obwohl er weiterkönnte, ist die Lücke für ihn vorbei. Hier wartet der zweite Zustand bis Tick 124 auf seine Bedingung, und der zweite Schritt darauf, dass seine Länge kürzer wird; der dritte dauert dann seine drei Ticks, einen davon schon in diesem:

```fuga clean value=1,2,2,2,3,3,4
(defenum Z (A) (B) (C) (D))
(let [t (+ (prev t 0) 1)]
  (match (states (A) ((A) (to (B) :after 0.5)) ((B) (to (C) :after 0.5 :when (= t 5))) ((C) (to (D) :after 0.05)))
    ((A) 1) ((B) 2) ((C) 3) ((D) 4)))
;; @ 2 :stands 2.0
```

```fuga clean effects=-,-,-,-,-,-,1->p
(let [t (+ (prev t 0) 1)]
  (sequence (wait 0.5) (wait (if (< t 5) 9.0 0.5)) (wait 0.05) (send 1 -> p)))
;; @ 2 :stands 2.0
```

Auch ein Swap nimmt mit, was übrig ist. Er kommt nach dem ersten Tick hinter der Lücke:

```fuga clean value=1,2,3,4,5,5
(defenum Z (A) (B) (C) (D) (E))
(match (states (A) ((A) (to (B) :after 0.5)) ((B) (to (C) :after 0.5)) ((C) (to (D) :after 0.5)) ((D) (to (E) :after 0.5)))
  ((A) 1) ((B) 2) ((C) 3) ((D) 4) ((E) 5))
;; @ 2 :stands 2.0
;; === swap 122
(defenum Z (A) (B) (C) (D) (E))
(match (states (A) ((A) (to (B) :after 0.5)) ((B) (to (C) :after 0.5)) ((C) (to (D) :after 0.5)) ((D) (to (E) :after 0.5)))
  ((A) 1) ((B) 2) ((C) 3) ((D) 4) ((E) 5))
```

```fuga clean effects=1->p,1->p,1->p,1->p,1->p,-
(sequence (repeat (send 1 -> p) (wait 0.5)))
;; @ 2 :stands 2.0
;; === swap 122
(sequence (repeat (send 1 -> p) (wait 0.5)))
```
