---
type: rule
id: STATES-21
title: "Die Zeit eines Automaten"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`named_states`, `timed_states` und `eval_state_time` in [[94-states]]"
---
# STATES-21 Die Zeit eines Automaten

> `(state-time x)` ist die Zeit des Zustands von `x`, einem Namen, den ein `let` an ein `states` bindet, eine `Duration`.

Aus S17 des Pakets ([[ADR-0145]], P7). Das Bild braucht dieselbe Zeit wie der Automat. Eine Ausnahme sagt [[STATES-34]]: Wo ein Ablauf das `states` nur bei der Ankunft rechnet, gibt es diese Zeit nicht. Nach dem Wechsel in Tick 3 beginnt sie neu:

```fuga clean value=0,1,2,0,1
(defenum Z (A) (B))
(let [z (states (A) ((A) (to (B) :after 0.05)))]
  (round-int (* 60.0 (seconds (state-time z)))))
```

Mit `back-to` geht sie weiter; im letzten Tick vor der Pause ist sie ein `tick-dt`, im ersten danach zwei:

```fuga clean value=0,1,0,1,0,2,3
(defenum Z (A) (Pause))
(defenum T (Halt) (Weiter))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(let [z (states (A) :events (port pult op)
          ((A) (to (Pause) :on (Halt)))
          ((Pause) (back-to (A) :on (Weiter)) (to (Pause) :after 0.0333)))]
  (round-int (* 60.0 (seconds (state-time z)))))
;; @ 3 pult op (Halt)
;; @ 9 pult op (Weiter)
```

Der Name gilt überall, wo man ihn sieht, auch in einem Element, einem `fn` und einer anderen Bindung; ein innerer Name verdeckt ihn ([[LET-04]]):

```fuga clean value=[0|0],[1|2],[2|4],[0|0]
(defenum Z (A) (B))
(let [n 0
      z (states (A) ((A) (to (B) :after 0.05)))
      ticks (fn [] (round-int (* 60.0 (seconds (state-time z)))))]
  (for-each [k [1 2]] (* k (ticks))))
```

```fuga clean value=0,1,1,1
(defenum Z (A) (B))
(let [z (states (A) ((A) (to (B) :after 1.0)))]
  (let [z (states (A) ((A) (to (B) :after 0.0166)) ((B) (to (A) :after 0.0166)))
        y (state-time z)]
    (if (> (state-time z) (seconds 0.0)) 1 0)))
```

In jeder Instanz eines Operators ist es die Zeit des Automaten dort:

```fuga clean value=[0|0],[1|1],[0|2]
(defenum Z (A) (B))
(defop alter [(t Float)] -> Int
  (let [z (states (A) ((A) (to (B) :after t)))]
    (round-int (* 60.0 (seconds (state-time z))))))
[(alter 0.0333) (alter 1.0)]
```

Was sie liest, steht nicht, solange die Zeit geht ([[INCR-09]]):

```pycon
>>> report('(defenum Z (A) (B))\n(let [z (states (A) ((A) (to (B) :after 1.0)))] (count [(state-time z)]))')
L L L L  (count [(state-time z)])
L L L L  [(state-time z)]
```
