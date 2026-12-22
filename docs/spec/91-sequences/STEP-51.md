---
type: rule
id: STEP-51
title: "Ein neuer Teil neben dem laufenden"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-51 Ein neuer Teil neben dem laufenden

> Kommt bei einem Swap in ein `together`, in dem der Ablauf steht, ein Teil neu hinzu, beginnt er im ersten Tick nach dem Swap.

Aus dem Bau des Pakets ([[ADR-0134]], Karte 8). Der Ablauf steht in einem `together`, und eine Stimme kommt dazu; es endet, wenn auch sie geendet hat ([[STEP-26]]):

```fuga clean effects=-,4->p,-,-,-,1->p,-
(sequence (together (wait 0.05)) (send 1 -> p))
;; === swap 1
(sequence (together (wait 0.05) (do (send 4 -> p) (wait 0.0666))) (send 1 -> p))
```

Ebenso, wenn der Swap Schritte, die nacheinander stehen, in ein `together` setzt, während der erste läuft:

```fuga clean effects=-,-,2->p,1->p,-
(sequence (do (wait 0.05) (send 1 -> p)) (do (wait 0.0) (send 2 -> p)))
;; === swap 1
(sequence (together (do (wait 0.05) (send 1 -> p)) (do (wait 0.0) (send 2 -> p))))
```

Ein Teil, der schon geendet hatte und einen Partner hat, ist nicht neu, wo er auch steht und auch, wenn man ihn ändert:

```fuga clean effects=-,1->p,-,-,3->p,-
(sequence (together (do (wait 0.0) (send 1 -> p)) (wait 0.0666)) (send 2 -> p))
;; === swap 2
(sequence (together (wait 0.0666) (do (wait 0.0) (send 1 -> p))) (send 3 -> p))
```

```fuga clean effects=-,1->p,-,-,3->p,-
(sequence (together (do (wait 0.0) (send 1 -> p)) (wait 0.0666)) (send 2 -> p))
;; === swap 2
(sequence (together (do (wait 0.0) (send 9 -> p)) (wait 0.0666)) (send 3 -> p))
```

Fehlt er in der neuen Fassung, ist nichts verloren, denn er hätte nichts mehr getan. Steht er dort hinter dem `together`, kommt er noch einmal dran:

```fuga clean effects=-,1->p,-,-,3->p,-
(sequence (together (do (wait 0.0) (send 1 -> p)) (wait 0.0666)) (send 2 -> p))
;; === swap 2
(sequence (together (wait 0.0666)) (send 3 -> p))
```

```fuga clean effects=1->p,-,-,-,1->p;2->p,-
(sequence (together (send 1 -> p) (wait 0.0666)) (send 2 -> p))
;; === swap 2
(sequence (together (wait 0.0666)) (send 1 -> p) (send 2 -> p))
```

Steht er in einem anderen `together` vor dem laufenden Schritt, hat der Ablauf dieses hinter sich, und keiner seiner Teile beginnt:

```fuga clean effects=1->p,-,-,-,3->p,-
(sequence (together (send 1 -> p) (wait 0.0666)) (send 2 -> p))
;; === swap 2
(sequence (together (send 1 -> p) (wait 0.0)) (wait 0.0666) (send 3 -> p))
```

Der neue Teil beginnt genau mit dem Tick:

```pycon
>>> trees = read('(sequence (together (wait 1.0) (wait 2.0)))')
>>> wert, cells, wirkungen = tick(trees, {((0,), PLACE): RUNNING_ON, ((0, 1, 1), STANDS): 0})
>>> cells[((0, 1, 2), STANDS)]
0
```

## Modell

```python
def ended_part(part, running, side):
    """Is this step of B a part of a together in which the sequence stands, but not in this part? Only then does it matter that it has ended."""
    return part is not None and part[:-1] in togethers(side) and any(lies_in(r, part[:-1]) for r in running) and not any(lies_in(r, part) for r in running)


def togethers(side):
    return {node.path for node in side.facts.notes.get('together', [])}
```
