---
type: rule
id: STATES-33
title: "Ein Start ohne Wert"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.value` in [[94-states]]"
---
# STATES-33 Ein Start ohne Wert

> Ein `states` beginnt in dem ersten Tick, in dem `start` einen Wert hat; bis dahin hat es keinen.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 4). So ist es auch am Startwert eines `prev` ([[FAIL-09]]). In Tick 2 beginnt der Zustand, und seine Zeit zählt von dort:

```fuga finding=W-HINWEIS-30@3 value=_,_,1,1,2,2
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)]
  (match (states (if (< n 2) (raise "still") (A))
           ((A) (to (B) :after 0.03)))
    ((A) 1) ((B) 2)))
```

Was hinter `:events` steht, rechnet auch in den Ticks davor, jedes Mal einmal; die Events darin sind verbraucht wie im ersten Tick ([[STATES-05]]):

```fuga finding=W-HINWEIS-30@5 value=_,_,1,1,2 effects=0->p,1->p,2->p,3->p,4->p
(defenum Z (A) (B))
(defenum T (Los))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(let [n (+ (prev n -1) 1)]
  (match (states (if (< n 2) (raise "still") (A)) :events (do (send n -> p) (port pult op))
           ((A) (to (B) :on (Los))))
    ((A) 1) ((B) 2)))
;; @ 2 pult op (Los)
;; @ 7 pult op (Los)
```

Später braucht niemand den Startwert mehr. Nach einem Reset beginnt der Zustand von vorn und braucht ihn wieder ([[FAIL-11]]):

```fuga finding=W-HINWEIS-30@4 value=1,2,2,_,1,2
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)]
  (match (reset-when (= n 3)
           (states (if (or (= n 1) (= n 3)) (raise "still") (A))
             ((A) (to (B) :when true))))
    ((A) 1) ((B) 2)))
```

Solange er keinen Wert hat, hat auch seine Zeit keinen ([[FAIL-02]]):

```fuga finding=W-HINWEIS-30@3 value=_,_,0,1,2
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)
      z (states (if (< n 2) (raise "still") (A)) ((A) (to (B) :after 1.0)))]
  (round-int (* 60.0 (seconds (state-time z)))))
```
