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

## Modell

```python
def names_known(place, cells, side):
    """Is each name that B binds before this step taken over, or an expression that can be computed now: neither a
    waiting step nor a pattern?"""
    step = written(place)
    prefix = place[:len(place) - len(step)]
    s, steps = next((s, steps) for s, steps in sequences(side.facts) for what, node in steps
                    if what in ('waits', 'lasts') and written_at(node, side.facts) == step)
    needed = []
    for what, node in steps:
        if what == 'let' and lies_in(step, node.path):
            names, exprs, body = let_parts(node)
            needed += [(node.path, n.text) for n, e in zip(names, exprs) if not is_blank(n) and noted(e, 'waiting-steps', side.facts)
                       and e.path < step and not lies_in(step, e.path)]
        if what == 'match':
            needed += [(branch_place(node, k), n.text) for k, (pattern, e) in enumerate(match_parts(node)[1])
                       if lies_in(step, branch_place(node, k)) for n in pattern_names(pattern)]
    return all((prefix + q, name) in cells for q, name in needed)
```
