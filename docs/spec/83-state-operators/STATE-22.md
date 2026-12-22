---
type: rule
id: STATE-22
title: "`since-enter`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-22 `since-enter`

> `(since-enter)` ist als `Duration` null, wenn `(entered?)` an derselben Stelle wahr ist, bei der ersten Aktivierung und nach einem Reset, und sonst der vorige Wert plus `tick-dt`.

Satz N22 in der Fassung von Nachtrag 3, die Antwort A auf die Karten 2 und 3 ([[ADR-0113]]). Es beginnt bei jedem Eintritt neu, ohne ein `reset-when` darum. Hier läuft der Zweig in den Ticks 1, 2, 5, 6 und 7:

```fuga clean value=0.0,0.01666666753590107,-1.0,-1.0,0.0,0.01666666753590107,0.03333333507180214
(let [t (+ (prev t 0) 1)]
  (if (or (= t 3) (= t 4)) -1.0 (seconds (since-enter))))
```

Auf oberster Ebene ist es die Zeit, seit der die Island läuft:

```fuga clean value=0.0,0.01666666753590107,0.03333333507180214,0.05000000074505806
(seconds (since-enter))
```

In einem Operator zählt der Kontext seines Aufrufs ([[ENTER-02]]):

```fuga clean value=0.0,-1.0,0.0,0.01666666753590107
(defop dauer [] -> Float (seconds (since-enter)))
(let [t (+ (prev t 0) 1)]
  (if (= t 2) -1.0 (dauer)))
```

In einem `for-each` ist es das Element:

```fuga clean value=[0.0|0.0],[0.01666666753590107|0.01666666753590107],[0.03333333507180214|0.03333333507180214|0.0]
(let [t (+ (prev t 0) 1)]
  (for-each [x (if (< t 3) [1 2] [1 2 3]) :key x] (seconds (since-enter))))
```

```fuga finding=E-TYP-09@1
(* 0.05 (since-enter))
```

Ein Reset lässt die Zeit neu beginnen, ohne dass der Zweig neu eintritt ([[ENTER-06]]), wie bei `time-true` ([[STATE-20]]):

```fuga clean value=0.0,0.01666666753590107,0.0,0.01666666753590107
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (seconds (since-enter))))
```

Bringt erst ein Swap den Operator in einen Kontext, der schon läuft, beginnt die Zeit mit dem Swap, denn ein Swap ist kein Eintritt ([[ENTER-13]]):

```fuga clean value=-1.0,-1.0,0.0,0.01666666753590107 ticks=4
-1.0
;; === swap 2
(seconds (since-enter))
```

## Modell

```python
@state_operator(Signature('since-enter', [], {}, DURATION, {}), 'hält die Zeit seit dem Eintritt')
def step_since_enter(before, node, run):
    span = NO_TIME if eval_entered(node, None, run) or before is None else longer(before, node, run)
    return span, span
```
