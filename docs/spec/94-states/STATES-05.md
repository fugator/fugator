---
type: rule
id: STATES-05
title: "Der erste Tick"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.value` und `CELLS` in [[94-states]]"
---
# STATES-05 Der erste Tick

> Ein `states` ist Zustand seines Kontexts; in dem Tick, in dem dieser Zustand beginnt, gilt `start`, keine Zeile trifft zu, und die Events dieses Ticks sind verbraucht.

S4 des Pakets ([[ADR-0145]], P3). `:when true` trifft schon in Tick 0 zu und wechselt erst in Tick 1:

```fuga clean value=1,2,2
(defenum Z (A) (B))
(match (states (A) ((A) (to (B) :when true))) ((A) 1) ((B) 2))
```

Mit einem Reset beginnt er von vorn ([[RESET-02]]), in einem Zweig, der nicht läuft, macht er Pause ([[PREV-03]]), und in einem `for-each` hat jedes Element seinen eigenen:

```fuga clean value=1,2,3,1,2,3
(defenum Z (A) (B) (C))
(let [n (+ (prev n -1) 1)]
  (match (reset-when (= n 3)
           (states (A) ((A) (to (B) :when true)) ((B) (to (C) :when true))))
    ((A) 1) ((B) 2) ((C) 3)))
```

```fuga clean value=1,1,0,0,0,1,2,2
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)]
  (if (and (> n 1) (< n 5))
      0
      (match (states (A) ((A) (to (B) :after 0.05))) ((A) 1) ((B) 2))))
```

```fuga clean value=[1|1],[1|2],[1|2],[2|2]
(defenum Z (A) (B))
(for-each [t [0.05 0.0166]]
  (match (states (A) ((A) (to (B) :after t))) ((A) 1) ((B) 2)))
```

Ein Event im ersten Tick ist verbraucht. Der Zweig läuft ab Tick 2, und erst der zweite Tipp, in Tick 3, wechselt:

```fuga clean value=0,0,1,2,2
(defenum Z (A) (B))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(let [n (+ (prev n -1) 1)
      e (port pult op)]
  (if (< n 2) 0 (match (states (A) :events e ((A) (to (B) :on (Tipp)))) ((A) 1) ((B) 2))))
;; @ 3 pult op (Tipp)
;; @ 5 pult op (Tipp)
```

In einem `fn` steht deshalb keiner ([[FN-02]]):

```fuga finding=E-REIN-01@2
(defenum Z (A) (B))
(let [f (fn [] (states (A) ((A) (to (B) :when true))))] (f))
```
