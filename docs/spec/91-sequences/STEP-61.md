---
type: rule
id: STEP-61
title: "Ein Loch kommt in eine Handlung, die schon geschehen ist"
status: decided
decisions:
  - "[[ADR-0183]]"
---
# STEP-61 Ein Loch kommt in eine Handlung, die schon geschehen ist

> Schiebt ein Swap den Schritt, vor dem ein Ablauf wegen eines Lochs wartet, in eine Handlung, in der auch ein Schritt steht, den der Ablauf mit demselben Text schon hinter sich hat, ist die Stelle ein Verlust; steht dieser Text in der neuen Fassung auch vor der Handlung, zählt er zuerst dort.

Sonst widersprächen sich hier zwei Regeln: Eine Handlung geschieht einmal ([[STEP-06]]), und eine mit einem Loch wartet als Ganze ([[STEP-31]]). Der Ablauf hat die 1 schon gesendet und wartet vor dem Loch. Der Swap fasst beides in ein `do`, und nun ginge die 1 mit ihm noch einmal hinaus. So wartet der Swap auf eine Bestätigung ([[SWAP-12]]), und bis dahin läuft die alte Fassung ([[SWAP-14]]):

```fuga clean effects=1->p,-,-,-,- unfinished=1,3
(sequence (send 1 -> p) _ (send 5 -> p))
;; === swap 2
(sequence (do (send 1 -> p) (when (< 1 0) _)) (send 5 -> p))
```

Nach der Bestätigung beginnt der Ablauf von vorn ([[STEP-43]]):

```fuga clean effects=1->p,-,1->p;5->p,-,- unfinished=1,3
(sequence (send 1 -> p) _ (send 5 -> p))
;; === swap 2 confirm
(sequence (do (send 1 -> p) (when (< 1 0) _)) (send 5 -> p))
```

Der Verlust kommt mit dem Swap, der die Handlung bringt, und nicht erst mit dem, der das Loch darin füllt:

```fuga clean effects=1->p,-,-,-,-,- unfinished=1,3
(sequence (send 1 -> p) _ (send 5 -> p))
;; === swap 2
(sequence (do (send 1 -> p) _) (send 5 -> p))
;; === swap 4
(sequence (do (send 1 -> p) (send 7 -> p)) (send 5 -> p))
```

Ebenso, wo die Handlung ein `let` oder ein `if` ist:

```fuga clean effects=1->p,-,-,- unfinished=1,3
(sequence (send 1 -> p) _ (send 5 -> p))
;; === swap 2
(sequence (let [x 1] (send 1 -> p) (when (< x 0) _)) (send 5 -> p))
```

```fuga clean effects=1->p,-,-,- unfinished=1,3
(sequence (send 1 -> p) _ (send 5 -> p))
;; === swap 2
(sequence (if (< 1 2) (do (send 1 -> p) (when (< 1 0) _)) (send 2 -> p)) (send 5 -> p))
```

Fehlt nur der Wert einer Handlung, wartet der Ablauf auch vor ihr, und es ist dasselbe:

```fuga clean effects=1->p,-,-,-,-,- unfinished=1,3,3
(sequence (send 1 -> p) (send _ -> p) (send 5 -> p))
;; === swap 2
(sequence (do (send 1 -> p) (send _ -> p) (when (< 1 0) _)) (send 5 -> p))
```

Steht in der Handlung nur Neues, geht nichts zweimal hinaus, und der Ablauf wartet vor ihr ([[STEP-56]]):

```fuga clean effects=1->p,-,-,-,3->p;7->p;5->p,- unfinished=1,3
(sequence (send 1 -> p) _ (send 5 -> p))
;; === swap 2
(sequence (send 1 -> p) (do (send 3 -> p) _) (send 5 -> p))
;; === swap 4
(sequence (send 1 -> p) (do (send 3 -> p) (send 7 -> p)) (send 5 -> p))
```

Steht der Text der Handlung, die schon geschehen ist, noch davor, ist der in der neuen Handlung ein weiterer, und er geschieht:

```fuga clean effects=1->p,-,-,-,1->p;7->p;5->p,- unfinished=1,3
(sequence (send 1 -> p) _ (send 5 -> p))
;; === swap 2
(sequence (send 1 -> p) (do (send 1 -> p) _) (send 5 -> p))
;; === swap 4
(sequence (send 1 -> p) (do (send 1 -> p) (send 7 -> p)) (send 5 -> p))
```

Der Zweig eines `if`, den der Ablauf nicht nahm, liegt nicht hinter ihm, solange er in dem `if` steht; was dort stand, ist in der Handlung neu:

```fuga clean effects=-,-,-,-,1->p;7->p;5->p,- unfinished=1,3
(sequence (if (< 1 0) (do (wait 0.0) (send 1 -> p)) (do (wait 0.0) _)) (send 5 -> p))
;; === swap 2
(sequence (if (< 1 0) (wait 0.0) (do (wait 0.0) (do (send 1 -> p) _))) (send 5 -> p))
;; === swap 4
(sequence (if (< 1 0) (wait 0.0) (do (wait 0.0) (do (send 1 -> p) (send 7 -> p)))) (send 5 -> p))
```

Hat ein `if` mit Schritten darin geendet, hält der Ablauf nicht mehr fest, welchen Zweig er nahm, und beide liegen hinter ihm. Dann fragt der Swap einmal zu viel:

```fuga clean effects=2->p,-,-,- unfinished=1,3
(sequence (if (< 1 0) (do (wait 0.0) (send 1 -> p)) (send 2 -> p)) _ (send 5 -> p))
;; === swap 2
(sequence (send 2 -> p) (do (send 1 -> p) _) (send 5 -> p))
```

## Modell

```python
def happens_twice(at, pairs, steps, before, p):
    """Would something the sequence did in A happen again in B, for the partner of a step it stands in or before lies in an
    action, which waits as a whole? What stands before that action in B is counted first. `at` as in parts_done."""
    def text(q, side):
        return as_code(p.reads(side)(side.nodes[q]))
    for x in at:
        whole = min((node.path for what, node in steps if what in ('unknown', None) and lies_in(pairs[x], node.path)), default=None)
        behind = [text(q, p.a) for q in dict.fromkeys(leaves(before, p.a)) if done_before(q, x, before)]
        for r in sorted(set(leaves(steps, p.b))) if whole else []:
            if text(r, p.b) in behind and (lies_in(r, whole) or done_before(r, whole, steps)):
                if lies_in(r, whole):
                    return True
                behind.remove(text(r, p.b))
    return False
```
