---
type: rule
id: STEP-55
title: "Was in einem together neu ist"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-55 Was in einem together neu ist

> Ein Teil eines laufenden `together` ist nach einem Swap nicht neu, wenn der Ablauf jeden Schritt darin, bei einem `do` jeden seiner Ausdrücke, mit demselben Text in der alten Fassung schon hinter sich hatte; hat der Swap Teile geändert, die schon geendet hatten, sind ebenso viele der übrigen nicht neu, von vorn gezählt.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 5), zu [[STEP-51]]. Sonst geschähe eine Handlung ein zweites Mal, nur weil der Swap sie an eine andere Stelle schreibt. Hier ist die 1 schon gesendet, und ein Schritt ganz vorn ändert daran nichts, obwohl derselbe Text zweimal dasteht:

```fuga clean effects=1->p,-,-,1->p;3->p,-
(sequence (together (send 1 -> p) (do (wait 0.05) (send 1 -> p))) (send 2 -> p))
;; === swap 2
(sequence (wait 1.0) (together (send 1 -> p) (do (wait 0.05) (send 1 -> p))) (send 3 -> p))
```

Ebenso, wenn der Swap Schritte, die der Ablauf schon hinter sich hat, mit dem laufenden in ein `together` setzt, einzeln oder als Gruppe; die 4 lag noch vor ihm und beginnt:

```fuga clean effects=1->p,2->p,4->p,3->p,-
(sequence (send 1 -> p) (wait 0.0) (send 2 -> p) (wait 0.05) (send 3 -> p) (send 4 -> p))
;; === swap 2
(sequence (together (do (send 1 -> p) (wait 0.0) (send 2 -> p)) (do (wait 0.05) (send 3 -> p)) (send 4 -> p)))
```

Auch ein `do`, das nur Handlungen fasst, macht aus ihnen nichts Neues:

```fuga clean effects=1->p;2->p,-,-,3->p,-
(sequence (send 1 -> p) (send 2 -> p) (wait 0.05) (send 3 -> p))
;; === swap 1
(sequence (together (do (send 1 -> p) (do (send 2 -> p))) (wait 0.05)) (send 3 -> p))
```

Jede Handlung der alten Fassung zählt dabei einmal, und ist auch nur ein Schritt des Teils neu, beginnt der Teil von vorn:

```fuga clean effects=1->p;2->p;1->p,-,-,3->p,-
(sequence (send 1 -> p) (send 2 -> p) (send 1 -> p) (wait 0.05) (send 3 -> p))
;; === swap 1
(sequence (together (send 1 -> p) (send 2 -> p) (send 1 -> p) (wait 0.05)) (send 3 -> p))
```

```fuga clean effects=1->p,9->p;1->p,-,3->p,-
(sequence (send 1 -> p) (wait 0.05) (send 3 -> p))
;; === swap 1
(sequence (together (do (send 9 -> p) (send 1 -> p)) (wait 0.05)) (send 3 -> p))
```

Ändert der Swap einen Teil, der schon geendet hatte, geschieht nichts; kommt daneben noch einer dazu, beginnt der hintere:

```fuga clean effects=-,1->p,-,-,3->p,-
(sequence (together (do (wait 0.0) (send 1 -> p)) (wait 0.0666)) (send 2 -> p))
;; === swap 2
(sequence (together (do (wait 0.0) (send 9 -> p)) (wait 0.0666)) (send 3 -> p))
```

```fuga clean effects=-,1->p,4->p,-,3->p,-
(sequence (together (do (wait 0.0) (send 1 -> p)) (wait 0.0666)) (send 2 -> p))
;; === swap 2
(sequence (together (do (wait 0.0) (send 9 -> p)) (wait 0.0666) (send 4 -> p)) (send 3 -> p))
```

Steht der Text eines solchen Teils auch davor, zählt zuerst der Teil; hier hat der Swap keinen geändert, und die 4 beginnt:

```fuga clean effects=-,-,1->p,4->p,3->p,-
(sequence (wait 0.0) (together (do (wait 0.0) (send 1 -> p)) (wait 0.0666)) (send 2 -> p))
;; === swap 3
(sequence (wait 0.0) (together (do (wait 0.0) (send 1 -> p)) (wait 0.0666) (send 4 -> p)) (send 3 -> p))
```

Wann ein solcher Teil geendet hat, weiß der Ablauf noch; ein Swap, der nichts ändert, verschiebt darum auch nichts von dem, was folgt ([[STEP-10]]):

```fuga clean effects=-,-,-,-,-,-,-,-,1->p,-,2->p,-
(sequence (together (wait 0.125) (do (wait 0.11) (wait 0.0))) (send 1 -> p) (wait 0.04) (send 2 -> p))
;; === swap 8
(sequence (together (wait 0.125) (do (wait 0.11) (wait 0.0))) (send 1 -> p) (wait 0.04) (send 2 -> p))
```

Der Zweig eines `if`, den der Ablauf nicht nahm, liegt nicht hinter ihm:

```fuga clean effects=-,1->p,-,3->p,-
(sequence (if false (send 1 -> p) (wait 0.05)) (send 2 -> p))
;; === swap 1
(sequence (together (send 1 -> p) (wait 0.05)) (send 3 -> p))
```

Ein neuer Teil, in dem ein Loch steht, ist kein geendeter; der Ablauf wartet dort, bis ein Swap es füllt ([[STEP-31]]):

```fuga clean effects=1->p,-,-,2->p,-,- unfinished=3
(sequence (send 1 -> p) (wait 0.05) (send 3 -> p))
;; === swap 1
(sequence (together _ (do (wait 0.05) (send 2 -> p))) (send 3 -> p))
```

```fuga clean effects=1->p,-,-,2->p,-,4->p;3->p unfinished=3
(sequence (send 1 -> p) (wait 0.05) (send 3 -> p))
;; === swap 1
(sequence (together _ (do (wait 0.05) (send 2 -> p))) (send 3 -> p))
;; === swap 5
(sequence (together (send 4 -> p) (do (wait 0.05) (send 2 -> p))) (send 3 -> p))
```

Auch hinter einem Schritt, der dauert ([[STEP-27]]), oder vor einem, dem noch ein Wert fehlt ([[STEP-30]]), hat der Ablauf die 1 schon gesendet:

```fuga clean effects=1->p,-,-,2->p,-
(sequence (send 1 -> p) (sequence (wait 0.05)) (send 2 -> p))
;; === swap 1
(sequence (together (send 1 -> p) (sequence (wait 0.05))) (send 2 -> p))
```

```fuga finding=W-HINWEIS-30@4,W-HINWEIS-30@10 effects=1->p,-,-,2->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (send 1 -> p)
    (wait (if (< n 3) (raise "still") 0.01))
    (send 2 -> p)))
;; === swap 2
(let [n (+ (prev n -1) 1)]
  (sequence
    (together (send 1 -> p)
              (wait (if (< n 3) (raise "still") 0.01)))
    (send 2 -> p)))
```

Ein Teil vor einem Schritt, der dauert, hatte geendet, als der Schritt begann. Hier begann mit ihm das Warten darin, und nach dem Swap sind beide Zeiten gleich lang ([[STEP-10]]):

```pycon
>>> s = begin(read('(sequence (send 1 -> p) (sequence (wait 1.0)))'), {})
>>> vor_dem_swap = next_instant(s.islands, s.cells, s.done)
>>> s = SWAPS[0](s, read('(sequence (together (send 1 -> p) (sequence (wait 1.0))))'), False)
>>> nach_dem_swap = next_instant(s.islands, s.cells, s.done)
>>> s.cells['main'][((0, 1, 1), ENDED)] == s.cells['main'][((0, 1, 2, 1), STANDS)]
True
```

## Modell

```python
def parts_done(at, ended, running, steps, before, p):
    """The parts of B, beside those the sequence stands in, that are not new, each with the time since it ended. `at` are
    the steps it stands in or behind in A, with their times, `running` their partners, `ended` the parts of A that have
    ended, with their times, `steps` the steps of B and `before` those of A. A step that lasts, or that waits for a value,
    has no time of its own: a part before it ended before this tick, and that one ends in a later one; no more counts (STEP-26)."""
    parts = [s.path for what, node in steps if what == 'together' and any(lies_in(r, node.path) for r in running)
             for s in node.items[1:] if not any(lies_in(r, s.path) for r in running)]
    behind = {q: ended[part] for part in ended for q in leaves(before, p.a) if lies_in(q, part)}
    behind.update({q: 0 if isinstance(at[x], str) else at[x] for x in at for q in leaves(before, p.a) if done_before(q, x, before)})    # it ended when x began, or earlier
    done = {}
    for part in parts:
        taken = []
        for r in [r for r in leaves(steps, p.b) if lies_in(r, part)]:
            taken += [q for q in behind if q not in taken and as_code(p.reads(p.a)(p.a.nodes[q])) == as_code(p.reads(p.b)(p.b.nodes[r]))][:1] or [None]
        if None not in taken:
            done[part] = min(behind.pop(q) for q in taken)
    changed = [part for part in ended if any(lies_in(q, part) for q in behind)]
    done.update({part: ended[c] for part, c in zip([part for part in parts if part not in done], changed)})
    return done


def leaves(steps, side):
    """The places of the actions, the waiting steps, the steps that last and the holes among these steps, each `do` taken apart."""
    return [q for what, node in steps if what in ('waits', 'lasts', 'unknown', None) for q in taken_apart(side.nodes[node.path])]


def taken_apart(node):
    """The place of this form, or of each expression in it if it is a `do`."""
    return [q for n in node.items[1:] for q in taken_apart(n)] if head_of(node) == 'do' else [node.path]


def done_before(q, x, steps):
    """Has a sequence that stands in the step x the step q behind it: does q come before x, in no other branch or part?"""
    if q >= x:
        return False
    return next((what for what, node in steps if node.path == shared(q, x)), None) not in ('if', 'when', 'match', 'together')
```
