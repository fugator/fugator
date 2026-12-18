---
type: rule
id: EVERY-16
title: "Ein geänderter reiner Körper läuft einmal"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "N6"
---
# EVERY-16 Ein geänderter reiner Körper läuft einmal

> Nach einem Swap läuft ein geänderter `every-when`-Körper einmal, wenn er rein ist.

Aus N6, Satz 1 ([[ADR-0074]], Satz N53). F5 mit dem Körper `(* 2 x)`: Fassung B ändert ihn nach Tick 2; er läuft in Tick 3, ohne dass seine Bedingung gilt, und wartet dann wieder auf sie:

```fuga clean value=10,10,60,60,100,100
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) x)]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) (* 2 x))]
  h)
```

## Modell

`swap` ([[69-swap]]) schreibt die Stelle jedes `every-when` auf, dessen Körper es ändert ([[EVERY-20]]) und der rein ist ([[EVERY-18]]). `forced` sagt `eval_every_when` ([[EVERY-02]]), dass der Körper läuft, auch wenn seine Bedingung nicht gilt; sobald er läuft, vergisst die Island seine Stelle (`ran_once`). So läuft er einmal, im ersten Tick nach dem Swap, in dem das `every-when` rechnet. Hier rechnet es nur in den ersten zwei von je vier Ticks; der geänderte Körper läuft in Tick 4, dem ersten davon nach dem Swap:

```fuga clean value=10,0,0,80,80,0
(let [t (+ (prev t 0) 1)]
  (if (< (mod t 4) 2)
    (every-when (= t 10) (* 10 t))
    0))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (< (mod t 4) 2)
    (every-when (= t 10) (* 20 t))
    0))
```

```python
def forced(node, run):
    """Does the body run because a swap changed it and it has not run since?"""
    islands = run.island.islands
    return islands is not None and written(node.path) in islands.forced.get(run.island.name, ())


def ran_once(node, run):
    """The body runs: after this, the swap no longer makes it run."""
    if run.island.islands is not None:
        run.island.islands.forced.get(run.island.name, set()).discard(written(node.path))


FORCED.append(forced)
RUNNING.append(ran_once)
```
