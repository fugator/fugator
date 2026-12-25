---
type: rule
id: STEP-52
title: "Zwei laufende Schritte beim Swap"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-52 Zwei laufende Schritte beim Swap

> Stehen die Partner zweier laufender Schritte in der neuen Fassung nicht in zwei Teilen eines `together`, ist die Stelle ein Verlust.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 4), zu S34. Nur in einem `together` steht ein Ablauf in zwei Schritten zugleich ([[STEP-26]]). Hier macht der Swap ein `if` daraus, und er hätte beide Zweige genommen; ohne Bestätigung läuft die alte Fassung weiter:

```fuga clean effects=-,-,-,-,3->p,-
(sequence (together (wait 0.05) (wait 0.0666)) (send 3 -> p))
;; === swap 1
(sequence (if true (wait 0.05) (wait 0.0666)) (send 3 -> p))
```

```fuga clean effects=-,-,-,-,3->p,-
(sequence (together (wait 0.0333) (wait 0.05)) (send 3 -> p))
;; === swap 2 confirm
(sequence (if true (wait 0.0333) (wait 0.05)) (send 3 -> p))
```

Ebenso, wenn die Teile in der neuen Fassung nacheinander stehen:

```fuga clean effects=-,-,-,-,1->p,2->p,-
(sequence (together (do (wait 0.05) (send 1 -> p)) (do (wait 0.0666) (send 2 -> p))))
;; === swap 1 confirm
(sequence (do (wait 0.05) (send 1 -> p)) (do (wait 0.0) (send 2 -> p)))
```

Zwei Teile, die der Swap vertauscht oder in ein weiteres `together` setzt, laufen weiter:

```fuga clean effects=-,-,-,1->p,2->p;3->p,-
(sequence (together (do (wait 0.05) (send 1 -> p)) (do (wait 0.0666) (send 2 -> p))))
;; === swap 1
(sequence (together (do (wait 0.0666) (send 2 -> p)) (together (do (wait 0.05) (send 1 -> p)) (nothing))) (send 3 -> p))
```

Ein Loch neben einem Schritt füllt, was an seiner Stelle steht ([[STEP-56]]). Steht dort eine Gruppe, in der auch der andere Schritt liegt, wäre der Ablauf vor ihr und zugleich in ihr; er kann dort nicht stehen, und die alte Fassung läuft weiter:

```fuga clean effects=-,-,-,-,2->p,- unfinished=1
(sequence (together _ (do (wait 0.0666) (send 2 -> p))) (send 3 -> p))
;; === swap 1
(sequence (together (do (wait 0.0666) (send 2 -> p)) (send 1 -> p)) (send 3 -> p))
```

## Modell

```python
def stands_together(running, steps):
    """Can a sequence with these steps stand in all these of them at once: do any two lie in two parts of a together?"""
    togethers = {node.path for what, node in steps if what == 'together'}
    return all(shared(q, r) in togethers for q in running for r in running if q < r)


def shared(q, r):
    """The place of the innermost form around these two steps; None where the second lies in the first."""
    return next((q[:i] for i, (a, b) in enumerate(zip(q, r)) if a != b), None)
```
