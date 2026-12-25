---
type: rule
id: STEP-35
title: "Ein neuer Name hinter der Stelle"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-35 Ein neuer Name hinter der Stelle

> Bindet die neue Fassung einen Namen an einer Stelle, die der Ablauf schon hinter sich hat, und die alte nicht, wird er im ersten Tick nach dem Swap gerechnet; ist sein Ausdruck ein Warteschritt, ist die Stelle des laufenden ein Verlust.

S35 des Pakets ([[ADR-0134]], R6). Der Ablauf wartet, und um den Warteschritt kommt ein `let`; `f` ist der Wert von `n` im ersten Tick nach dem Swap:

```fuga clean effects=-,-,-,2->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (wait 0.05)))
;; === swap 2
(let [n (+ (prev n -1) 1)]
  (sequence (let [f n] (wait 0.05) (send f -> p))))
```

Einen Namen, den die alte Fassung schon hält, übernimmt der Swap mit seinem Wert, auch wenn sich sein Ausdruck ändert:

```fuga clean effects=-,-,-,0->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (let [f n] (wait 0.05) (send f -> p))))
;; === swap 2
(let [n (+ (prev n -1) 1)]
  (sequence (let [f (* n 10)] (wait 0.05) (send f -> p))))
```

Auf ein Warten, das nie begonnen hat, gibt es keine Antwort. Der Swap braucht eine Bestätigung, und mit ihr beginnt der Ablauf von vorn ([[STEP-43]]):

```fuga clean effects=-,-,-,1->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (wait 0.05) (send 1 -> p)))
;; === swap 2
(let [n (+ (prev n -1) 1)]
  (sequence (let [f (wait-for (if (> n 2) (Some 5) (None)))] (wait 0.05) (send f -> p))))
```

```fuga clean effects=-,-,-,-,-,-,5->p
(let [n (+ (prev n -1) 1)]
  (sequence (wait 0.05) (send 1 -> p)))
;; === swap 2 confirm
(let [n (+ (prev n -1) 1)]
  (sequence (let [f (wait-for (if (> n 2) (Some 5) (None)))] (wait 0.05) (send f -> p))))
```

Stehen mehrere Abläufe im Programm, zählt für jeden sein eigener Weg; hier fehlt dem zweiten die Antwort, und die alte Fassung läuft weiter:

```fuga clean effects=-,-,-,7->p,-
(let [a (sequence (wait 0.05) (wait 1.0))]
  (sequence (wait 0.05) (send 7 -> p)))
;; === swap 2
(let [a (sequence (wait 0.05) (wait 1.0))]
  (sequence (let [f (wait-for (Some 8))] (wait 0.05) (send f -> p))))
```

Ebenso zählt in einem `for-each` für jedes Element, was sein eigener Ablauf hält. Der des ersten hat eine Antwort für `y`, der des zweiten nicht; er beginnt von vorn und wartet noch:

```fuga clean effects=-,-,-,-,4->p,-
(let [n (+ (prev n -1) 1)]
  (for-each [e [1 2] :key e]
    (sequence
      (if (= e 1)
        (let [y (wait-for (= n 1) :timeout 1.0)] (wait 0.05 :step a))
        (wait 0.05 :step b))
      (send n -> p))))
;; === swap 2 confirm
(let [n (+ (prev n -1) 1)]
  (for-each [e [1 2] :key e]
    (sequence
      (let [y (wait-for (= n 1) :timeout 1.0)]
        (if (= e 1) (wait 0.05 :step a) (wait 0.05 :step b)))
      (send n -> p))))
```

## Modell

```python
def names_behind(step, steps):
    """The names a sequence with these steps has bound when it stands in the step at this place, as in held_names."""
    return [(q, name, e) for q, name, e in held_names(steps) if lies_in(step, q) and (e is None or e.path < step and not lies_in(step, e.path))]


def names_known(step, steps, names, side):
    """Has the swap taken over each name bound before this step of B, or can it be computed now: is its expression
    neither a waiting step nor that of a pattern?"""
    return all((q, name) in names for q, name, e in names_behind(step, steps) if e is None or noted(e, 'waiting-steps', side.facts))
```
