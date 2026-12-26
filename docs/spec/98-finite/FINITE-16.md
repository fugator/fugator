---
type: rule
id: FINITE-16
title: "Der Name gibt, was die Zelle behält"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-16 Der Name gibt, was die Zelle behält

> Hat ein Name, auf den ein `prev` zurückblickt, in einem Tick einen Wert, ist es der, den seine Zelle danach hält.

Satz N1 zu W1 ([[ADR-0162]]), die Antwort von Johannes auf die Karte „Was soll man sehen, wenn eine Rückkopplung überläuft: die letzte Farbe oder Schwarz?“: die letzte gute Farbe. Eine Rückkopplung, die überläuft, bleibt hell stehen, statt schwarz zu werden:

```fuga clean value=1.0,2.0,2.0,3.0,4.0
(let [t (+ (prev t 0) 1)
      x (+ (prev x 0.0) (if (= t 3) (/ 0.0 0.0) 1.0))]
  x)
```

Ein Name ohne `prev` hat keine Zelle; er gibt, was sein Ausdruck gibt. Dasselbe `x` mit einem `prev` irgendwo gibt den alten Wert:

```fuga clean value=0.5,1.0,inf,-1.0
(let [t (+ (prev t 0) 1)
      x (/ 1.0 (- 3.0 (float t)))]
  x)
```

```fuga clean value=0.5,1.0,1.0,-1.0
(let [t (+ (prev t 0) 1)
      x (/ 1.0 (- 3.0 (float t)))
      d (prev x 0.0)]
  x)
```

Ebenso, was aus dem Namen gerechnet wird. `s` summiert `x` auf und zählt die 2 noch einmal:

```fuga clean value=1.0,3.0,5.0,9.0,14.0
(let [t (+ (prev t 0) 1)
      x (if (= t 3) (/ 1.0 0.0) (float t))
      d (prev x 0.0)
      s (+ (prev s 0.0) x)]
  s)
```

Das gilt für jeden Namen: einen Parameter, ein Element eines `for-each`, einen Namen in einem Muster, einen Eingang einer Island, und auch, wo der `prev` nur ein Feld nennt.

```fuga clean value=1.0,2.0,2.0,4.0
(defop f [(x Float)] -> Float (let [d (prev x 0.0)] x))
(let [t (+ (prev t 0) 1)]
  (f (if (= t 3) (/ 1.0 0.0) (float t))))
```

```fuga clean value=[1.0],[2.0],[2.0],[4.0]
(let [t (+ (prev t 0) 1)]
  (for-each [x [(if (= t 3) (/ 1.0 0.0) (float t))]]
    (let [d (prev x 0.0)] x)))
```

```fuga clean value=1.0,2.0,2.0,4.0
(let [t (+ (prev t 0) 1)]
  (match (Some (if (= t 3) (/ 1.0 0.0) (float t)))
    ((Some x) (let [d (prev x 0.0)] x))
    ((None) 0.0)))
```

```fuga clean value=1.0,2.0,2.0,4.0
(defenum Licht (Farbe Float) (Schwarz))
(let [t (+ (prev t 0) 1)]
  (xfade (Farbe (if (= t 3) (/ 1.0 0.0) (float t)))
    ((Farbe x) (let [d (prev x 0.0)] x))
    ((Schwarz) 0.0)))
```

```fuga clean value=[1.0|7.0],[2.0|7.0],[2.0|7.0],[4.0|7.0]
(defrecord P (a Float) (b Float))
(let [t (+ (prev t 0) 1)
      p (P :a (if (= t 3) (/ 1.0 0.0) (float t)) :b 7.0)
      d (prev p.b 0.0)]
  [p.a p.b])
```

`hold-when` steht für ein `let` mit einem `prev` ([[REWRITE-03]]), also gibt es ebenfalls den gehaltenen Wert:

```fuga clean value=1.0,2.0,2.0,4.0
(let [t (+ (prev t 0) 1)]
  (hold-when true (if (= t 3) (/ 1.0 0.0) (float t)) :init 0.0))
```

Ein `readback` ist kein `prev`: Der Name, den es liest, zeigt weiter, was er ist, und nur das `readback` bekommt den alten Wert ([[GPU-57]]):

```fuga clean value=gpu[1.0],gpu[2.0],gpu[NaN],gpu[4.0] size=2x1
(let [t (+ (prev t 0) 1)
      x (if (= t 3) (/ 0.0 0.0) (float t))
      g (mean (generate (rel 1.0) (fn [p] x)) :else 0.0)
      r (readback g 0.0)]
  g)
```

Ein `prev` oder ein `every-when` ohne Namen dazwischen ist kein Name: `(every-when true p)` gibt in jedem Tick, was `p` gibt ([[ZS-20]]), auch NaN. Scheitert ein Ausdruck, hat sein Name in diesem Tick keinen Wert, auch nicht den alten ([[FAIL-07]]):

```fuga finding=W-HINWEIS-30@2 value=1.0,2.0,_,3.0
(let [t (+ (prev t 0) 1)
      x (+ (prev x 0.0) (if (= t 3) (raise "x") 1.0))]
  x)
```

## Modell

```python
LOOKED_BACK = 'held'             # the run's types name each name that a cell keeps for a later tick


@functools.lru_cache(maxsize=32)
def names_held(trees):
    """For the run: (LOOKED_BACK, name) -> {the place of its cell (site): what looks back at it}, for each name that a
    prev or a readback looks back at (PREV-02) or that a sequence keeps (STEP-22)."""
    facts, names = facts_of(trees), {}
    for place, name in {n for kept in KEPT for n in kept(facts)}:
        names.setdefault((LOOKED_BACK, name), {})[place] = 'sequence'
    read = {node.items[1].path for node in facts.notes.get('readbacks', [])}
    for use, by in [(u, 'readback') for u in facts.uses if u.path in read] + [(p.target, 'prev') for p in facts.notes.get('prevs', []) if p.target]:
        if use.binding:
            names.setdefault((LOOKED_BACK, use.binding.name), {})[cell_place(use.binding, facts)] = by
    return names


TYPED.append(names_held)


def kept_guarded(cell, value, run):
    places = run.types.get((LOOKED_BACK, cell[1]), {}) if cell[1] is not None else {site(cell): 'state'}
    looked_back = places.get(site(cell)) if places else None
    if looked_back is None or not is_guarded(run):       # no cell, or one that takes everything (ISLAND-43)
        run.fresh[cell] = value
        return value
    held = run.fresh[cell] = into_guarded(value, run.cells.get(cell), run)
    return filled_from(held, value) if looked_back == 'prev' else value


GUARD['kept'] = kept_guarded
```
