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

`swap` ([[69-swap]]) schreibt die Stelle jedes `every-when` auf, dessen Körper es ändert ([[EVERY-20]]) und der rein ist ([[EVERY-18]]). `forced` sagt `eval_every_when` ([[EVERY-02]]), dass der Körper im ersten Tick seiner Island nach dem Swap läuft; danach vergisst die Island die Stellen.

```python
def forced(node, run):
    """Does the body run in this tick because a swap changed it?"""
    islands = run.island.islands
    return islands is not None and written(node.path) in islands.forced.get(run.island.name, ())


FORCED.append(forced)
```
