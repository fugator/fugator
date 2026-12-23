---
type: rule
id: STEP-18
title: "Jeder Schritt beginnt neu"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-18 Jeder Schritt beginnt neu

> Zustand in einem Schritt beginnt neu, so oft der Ablauf an ihm ankommt.

S18 des Pakets ([[ADR-0134]], Karte 6). Ein Schritt hat einen Anfang und ein Ende, wie ein Element, das verschwindet und wiederkommt ([[EACH-16]]). Jeder Blitz klingt von vorn aus:

```fuga clean value=1.0,0.800000011920929,0.64000004529953,0.0,0.0,0.0,1.0,0.800000011920929,0.64000004529953,0.0
(defop ausklang [] -> Float
  (let [h (* 0.8 (prev h 1.25))] h))
(sequence
  (repeat
    (stay (ausklang) :for 0.05)
    (stay 0.0 :for 0.05)))
```

Das gilt auch, wo ein Schritt endet und in demselben Tick wieder beginnt, und auch für `c`:

```fuga clean value=1,2,1,2,1
(sequence (repeat (stay (let [h (+ (prev h 0) 1)] h) :for 0.03)))
```

```fuga clean effects=-,-,1->p,-,1->p
(sequence
  (repeat
    (wait-for (= (let [h (+ (prev h 0) 1)] h) 3))
    (send 1 -> p)))
```

Mit einem Schritt endet auch sein Zustand; was außerhalb des Ablaufs steht und nur seinen Wert liest, macht dagegen weiter, wo es stand ([[PREV-03]]). Weil in einem Schritt nichts einfriert, ist er auch kein Zweig, in dem derselbe Operator mit Zustand ein zweites Mal stehen könnte und das Modell anhielte (Kasten `instances` in [[52-defop]]):

```fuga clean value=1,2,3,1,2,3
(defop zaehler [] -> Int
  (let [k (+ (prev k 0) 1)] k))
(sequence (stay (zaehler) :for 0.05) (stay (zaehler)))
```

Ebenso wenig ist es der Zweig eines `if`, das ein Schritt ist oder in einer Handlung steht:

```fuga clean value=1,2,3,1,2
(defop zaehler [] -> Int
  (let [k (+ (prev k 0) 1)] k))
(sequence (if true (stay (zaehler) :for 0.05) (stay 0 :for 0.05)) (stay (zaehler)))
```

```fuga finding=W-HINWEIS-26@3 effects=1->p,-
(defop zaehler [] -> Int
  (let [k (+ (prev k 0) 1)] k))
(sequence (if true (send (zaehler) -> p) (send (zaehler) -> p)))
```

Ein `if` in einem Warteschritt ist ein Zweig wie sonst:

```fuga clean open=instances
(defop zaehler [] -> Int
  (let [k (+ (prev k 0) 1)] k))
(let [n (+ (prev n 0) 1)]
  (sequence (stay (if (< n 2) (zaehler) (zaehler)))))
```

Was in einem Schritt steht, darf die Runtime beim nächsten Mal neu rechnen, wie in einem Zweig, der beim Eintritt neu beginnt ([[INCR-22]]); der Bericht sagt dort D:

```pycon
>>> report('(sequence (repeat (stay (count [1 2]) :for 0.05) (stay 0 :for 0.05)))', ticks=9)
L S S - - - D S S  (count [1 2])
L S S - - - D S S  [1 2]
```

Endet ein Schritt und beginnt in demselben Tick wieder, gilt der Buchstabe des zweiten Mals. Hier endet das Warten in den Ticks 2, 4 und 6, und im zweiten Bericht ist `h` beim zweiten Mal wieder 1:

```pycon
>>> report('(sequence (repeat (wait-for (= (let [h (+ (prev h 0) 1)] (+ h (count [1 2]))) 5))))', ticks=7)
L S D S D S D  (count [1 2])
L S D S D S D  [1 2]
>>> report('(sequence (repeat (wait-for (= (let [h (+ (prev h 0) 1)] (count (range h))) 3))))', ticks=7)
L L L L L L L  (count (range h))
L L L L L L L  (range h)
```

## Modell

```python
def begun(path, run):
    """The run for a step the sequence comes to: no state in it holds anything yet."""
    run.anew.append(path)
    return Run({cell: v for cell, v in run.cells.items() if not lies_in(cell[0], path)},
               run.fresh, run.anew, run.types, run.effects, run.island, run.slower, run.size)


def left_behind(path, run):
    """A step has ended: its state ends with it."""
    run.anew.append(path)
    for cell in [c for c in run.fresh if lies_in(c[0], path)]:
        del run.fresh[cell]
```
