---
type: rule
id: LINE-21
title: "Der Abspielkopf"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-21 Der Abspielkopf

> `(playhead t :run c)` ist eine Stelle auf der Timeline `t`: im ersten Tick 0, danach die des vorigen Ticks und, wenn `c` wahr ist, `tick-dt` dazu; ohne `:run` läuft sie immer.

T15 des Pakets ([[ADR-0145]], Karte 4: „A: Das Programm“). In den Ticks 2 bis 4 steht er:

```fuga clean value=0,1,1,1,1,2,3
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck)
(let [n (+ (prev n -1) 1)] (tick (playhead stueck :run (or (< n 2) (> n 4)))))
```

```fuga clean value=0,1,2
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck)
(tick (playhead stueck))
```

Steht er, dann genau:

```fuga clean value=true,true,true
(Timeline stueck)
(= (playhead stueck :run false) (seconds 0.0))
```

Im ersten Tick steht er auf 0, auch wenn er nicht läuft oder schon wieder laufen soll. Er ist Zustand seines Kontexts und macht mit ihm Pause ([[PREV-03]]), beginnt mit `reset-when` von vorn (Z3) und läuft in einem `every-when` mit dessen `tick-dt`:

```fuga clean value=0,1,-1,-1,2
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck)
(let [n (+ (prev n -1) 1)] (if (or (= n 2) (= n 3)) -1 (tick (playhead stueck))))
```

```fuga clean value=0,1,2,0,1
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck)
(let [n (+ (prev n -1) 1)] (reset-when (= n 3) (tick (playhead stueck))))
```

```fuga clean value=0,0,2,2,4
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck)
(every-when (pulse-every 2) (tick (playhead stueck)))
```

Fehlt ihm in einem Tick ein Wert, steht er in diesem Tick wie jeder Operator mit Zustand ([[FAIL-03]]):

```fuga finding=W-HINWEIS-30@3 value=0,1,_,2,3
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck)
(let [n (+ (prev n -1) 1)] (tick (playhead stueck :run (if (= n 2) (raise "still") true))))
```

Ein `playhead` und ein `passed?` halten eine Zeit, und das geht in einem GPU-Körper nicht ([[STATE-40]]):

```fuga finding=E-TYP-09@3,E-TYP-09@4
(Timeline stueck (Marker m 0:01))
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))
      a  (for-each [p ps] (seconds (playhead stueck)))
      b  (for-each [p ps] (if (passed? stueck.m (seconds p)) 1.0 0.0))]
  1)
```

Ein `playhead` und ein `passed?` lesen `tick-dt`, auch wo es nicht dasteht ([[ISLAND-34]]):

```pycon
>>> [tick_inputs(read('(Timeline stueck (Marker m 0:01))\n' + text)) for text in ('(playhead stueck)', '(passed? stueck.m (seconds 1.0))')]
[{'main': ('tick-dt',)}, {'main': ('tick-dt',)}]
```

Zwei Köpfe auf einer `Timeline` sind zwei (Z8), und als Zustand steht er nicht in einem `fn` ([[FN-02]]):

```fuga finding=E-REIN-01@2
(Timeline stueck)
(let [f (fn [x] (playhead stueck))] (seconds (f 1)))
```

```fuga finding=E-AUFRUF-01@4,E-AUFRUF-01@5,E-TYP-09@2,E-TYP-09@3
(Timeline stueck)
(let [a (playhead stueck :run 1)
      b (playhead stueck :to (seconds 1.0))
      c (playhead stueck :loop true)
      d (playhead stueck true)]
  1)
```

Was in ihm steht, bleibt in einem Swap bei ihm, auch neben einem zweiten ([[SWAP-20]]). Das `prev`, das im ersten dazukommt, beginnt mit null, und das zweite liest seine 20:

```fuga finding=W-ZUSTAND-03@3,W-ZUSTAND-03@4,W-ZUSTAND-03@8,W-ZUSTAND-03@8,W-ZUSTAND-03@9 effects=0->p;0->q,1->p;10->q,2->p;20->q,9006->p;60->q ticks=4
(Timeline stueck)
(let [n (+ (prev n 0) 1)]
  [(playhead stueck :run (do (send (prev (* 1 n) 0) -> p) true))
   (playhead stueck :run (do (send (prev (* 10 n) 0) -> q) true))])
;; === swap 2
(Timeline stueck)
(let [n (+ (prev n 0) 1)]
  [(playhead stueck :run (do (send (+ (prev (* 2 n) 0) (* 1000 (prev (* 3 n) 0))) -> p) true))
   (playhead stueck :run (do (send (prev (* 20 n) 0) -> q) true))])
```

## Modell

```python
def moved(before, dt, loops, leave):
    """What a playhead holds after a tick in which it goes on by dt."""
    loop, now = around(before.at, loops), before.at + dt
    if loop is not None and now >= loop[1] and not (before.leaves or leave):    # LINE-24
        return Head(loop[0] + now - loop[1], False)       # LINE-23
    return head_at(now, loops, leave or before.leaves and around(now, loops) == loop)


def head_at(place, loops, leaves):
    """The head at this place; where it lies in no Loop there is nothing yet that :leave could lead out of."""
    return Head(place, leaves and around(place, loops) is not None)


def around(place, loops):
    """The Loop a place lies in; None where it lies in none."""
    return next((loop for loop in loops if loop[0] <= place < loop[1]), None)
```
