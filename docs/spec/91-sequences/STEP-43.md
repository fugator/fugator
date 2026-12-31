---
type: rule
id: STEP-43
title: "Die Stelle ist verloren"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-43 Die Stelle ist verloren

> Hat ein Schritt, in dem der Ablauf steht, keinen Partner, ist aller Zustand dieses Ablaufs ein Verlust, und nach der Bestätigung beginnt er von vorn.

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

Ein äußerer Ablauf bleibt, wo er war, wenn sein Schritt einen Partner hat; nur der innere beginnt von vorn:

```fuga clean effects=1->p,4->p,-,2->p;3->p,-
(sequence (send 1 -> p) (sequence (wait 0.05) (send 2 -> p)) (send 3 -> p))
;; === swap 1 confirm
(sequence (send 1 -> p) (sequence (send 4 -> p) (wait 0.0333) (send 2 -> p)) (send 3 -> p))
```

## Modell

```python
def kept_by_sequences(there, p, state, cells):
    """Each sequence of A keeps in B what a run of B could hold: the steps it stands in and all it holds, or nothing."""
    for whole in [place for place, name in there if name == PLACE]:
        if not there[(whole, PLACE)]:                    # lost, by itself or with a sequence around it
            continue
        old, now = written(whole), there[(whole, PLACE)][0]
        prefix, steps, pairs = now[:len(now) - len(written(now))], steps_at(written(now), p.b), partners(old, written(now), p)
        around, own = whole[:len(whole) - len(old)], list(keys_of_steps(old, p.a))
        stands, ended = [{q: state[(around + q, name)] for q in own for name in names if (around + q, name) in there} for names in ((STANDS, BEFORE), (ENDED,))]
        running = [pairs.get(q) for q in stands or ended]    # one that has ended stands behind its last step (STEP-50)
        names = {(written(cell[0]), cell[1]) for cell in there.values() if cell and cell[0] == prefix + written(cell[0])}    # in the same element
        if not (all(q and names_known(q, steps, names, p.b) for q in running) and stands_together(running, steps)
                and not happens_twice(stands, pairs, steps, steps_at(old, p.a), p)      # STEP-61
                and (stands or not never_ends(step_at(running[0], steps, p.b), p.b.facts))
                and (p.b.types[written(now)] in ('Unit', '?') or not may_end(steps_of(written(now), p.b.facts), running, p.b.facts))):     # STEP-59
            for cell in there:                           # what else lies at its own place belongs to the step of an outer sequence
                if lies_in(cell[0], whole) and (cell[0] != whole or cell[1] == PLACE):
                    there[cell] = None
            continue
        for q in ended:
            del there[(around + q, ENDED)]
        since = parts_done(stands or ended, ended if stands else {}, running, steps, steps_at(old, p.a), p)
        if not stands:
            since[running[0]] = ended[max(ended)]
        for q in since:
            cells[(prefix + q, ENDED)] = since[q]
        bound = {(q, name) for r in running for q, name, e in names_behind(r, steps)}
        rounds = {(node.path, LEFT) for what, node in steps if what == 'repeat' and repeat_parts(node)[0] is not None and any(lies_in(r, node.path) for r in running)}
        for q, name in [(q, name) for q, name, e in held_names(steps_at(old, p.a))] + [(q, LEFT) for q in own]:
            cell = there.get((around + q, name))
            if cell and (written(cell[0]), name) not in bound | rounds:     # STEP-53
                there[(around + q, name)] = None


def step_at(place, steps, side):
    return next(node for what, node in steps if what != 'asked' and node.path == place)


UNDONE.append(kept_by_sequences)
```
