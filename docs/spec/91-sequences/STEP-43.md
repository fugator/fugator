---
type: rule
id: STEP-43
title: "Die Stelle ist verloren"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-43 Die Stelle ist verloren

> Hat ein Schritt, in dem der Ablauf steht, kein Gegenstück, ist aller Zustand dieses Ablaufs ein Verlust, und nach der Bestätigung beginnt er von vorn.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), zu R6 und S34. Sonst hielte der Ablauf Namen und Runden aus einem Weg, den er noch einmal geht. Hier beginnt nach der Bestätigung auch das `repeat` wieder mit der ersten von drei Runden:

```fuga clean effects=1->p,-,1->p,5->p,-,-,5->p,-,-,5->p,-,-,9->p
(sequence (repeat :times 3 (send 1 -> p) (wait 0.0333)) (send 9 -> p))
;; === swap 3 confirm
(sequence (repeat :times 3 (send 5 -> p) (wait 0.05)) (send 9 -> p))
```

Steht der Ablauf in einem `together` in zwei Schritten und findet der Swap nur einen, ist auch der andere verloren:

```fuga clean effects=-,3->p,-,-,1->p,-,2->p,-
(sequence (together (do (wait 0.05) (send 1 -> p)) (do (wait 0.0666) (send 2 -> p))))
;; === swap 1 confirm
(sequence (together (do (wait 0.05) (send 1 -> p)) (do (send 3 -> p) (wait 0.0833) (send 2 -> p))))
```

Ein äußerer Ablauf bleibt, wo er war, wenn sein Schritt ein Gegenstück hat; nur der innere beginnt von vorn:

```fuga clean effects=1->p,4->p,-,2->p;3->p,-
(sequence (send 1 -> p) (sequence (wait 0.05) (send 2 -> p)) (send 3 -> p))
;; === swap 1 confirm
(sequence (send 1 -> p) (sequence (send 4 -> p) (wait 0.0333) (send 2 -> p)) (send 3 -> p))
```

## Modell

```python
def lost_together(there, p):
    """Where a step a sequence stands in finds no partner, or its partner stands behind a name nobody can compute anew
    (STEP-35), the sequence loses all it holds."""
    for cell in list(there):
        place, name = cell
        if name == LEFT and there[cell] and repeat_parts(p.b.nodes[written(there[cell][0])])[0] is None:
            there[cell] = None                            # without :times it holds none
        if name == STANDS and not (there[cell] and names_known(there[cell][0], there.values(), p.b)):
            step = written(place)
            s = next(s for s, steps in sequences(p.a.facts) for what, node in steps
                     if what in ('waits', 'lasts') and written_at(node, p.a.facts) == step)
            whole = place[:len(place) - len(step)] + s.path
            for c in there:                              # what else lies at its own place belongs to the step of an outer sequence
                if lies_in(c[0], whole) and (c[0] != whole or c[1] == PLACE):
                    there[c] = None


UNDONE.append(lost_together)
```
