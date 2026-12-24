---
type: rule
id: STATE-03
title: "Was in einem GPU-Körper stehen darf"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "Was keine Regel in einem GPU-Körper verbietet, darf dort stehen ([[GPU-17]]); was eine Liste anlegt, nennt `MADE` ([[GPU-29]]), und an dem, was in `Duration` zählt, hält `timed_on_the_gpu` an"
---
# STATE-03 Was in einem GPU-Körper stehen darf

> `rising`, `falling`, `changed?`, `became?`, `first?`, `smooth` und `pulse-every` dürfen in einem GPU-Körper stehen, wo ein Operator mit Zustand stehen darf.

Satz N3 zu P2 ([[ADR-0113]]). Zustand steht in einem GPU-Körper nur in einem `for-each` über einen Pool; dort hat jeder Platz seinen eigenen:

```fuga clean value=gpu<0.0|0.0>,gpu<0.0|0.0>,gpu<1.0|1.0>
(let [t (+ (prev t 0) 1)
      ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (if (rising (< 2 t)) 1.0 0.0)))
```

```fuga clean value=gpu<0.0|0.0>,gpu<0.0|0.0>,gpu<1.0|1.0>
(let [t (+ (prev t 0) 1)
      ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (if (falling (< t 3)) 1.0 0.0)))
```

```fuga clean value=gpu<0.0|0.0>,gpu<0.0|0.0>,gpu<1.0|1.0>
(let [t (+ (prev t 0) 1)
      ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (if (changed? (< t 3)) 1.0 0.0)))
```

```fuga clean value=gpu<0.0|0.0>,gpu<0.0|0.0>,gpu<1.0|1.0>
(defenum Farbe (Nass) (Trocken))
(let [t (+ (prev t 0) 1)
      ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (if (became? (if (< t 3) (Nass) (Trocken)) Trocken) 1.0 0.0)))
```

```fuga clean value=gpu<1.0|1.0>,gpu<0.0|0.0>
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (if (first?) 1.0 0.0)))
```

```fuga clean value=gpu<1.0|1.0>,gpu<0.0|0.0>,gpu<1.0|1.0>
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (if (pulse-every 2) 1.0 0.0)))
```

```fuga clean value=gpu<0.5|0.5>,gpu<0.5|0.5>
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (smooth p 0.1)))
```

Im Delegate von `generate` steht kein Zustand ([[RASTER-14]]):

```fuga finding=E-LIFT-02@1,E-REIN-01@1 size=2x1
(generate (rel 1.0) (fn [p] (if (rising (< 0.5 p.uv.x)) 1.0 0.0)))
```

Die übrigen gehen dort nicht. `history`, `gather`, `added` und `removed` legen eine Liste an ([[GPU-29]]):

```fuga finding=E-GPU-04@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (count (history p :depth 3))))
```

```fuga finding=E-GPU-04@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (count (removed (range 3) :key (fn [x] x)))))
```

Jede solche Liste ist ein Fehler für sich, auch eine in einer anderen:

```fuga finding=E-GPU-04@3,E-GPU-04@4
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps]
    (count (history
      (history p :depth 2) :depth 3))))
```

`time-true`, `since-enter`, `debounce` und `pulse-rate` zählen in `Duration`, und die ist kein Texel-Typ ([[RASTER-90]]). Was dort gilt, fragt [[NR-125]]. Wer je Teilchen Zeit braucht, zählt `(seconds tick-dt)` in einem `Float`:

```fuga clean value=gpu<0.01666666753590107|0.01666666753590107>,gpu<0.03333333507180214|0.03333333507180214>
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (let [s (+ (prev s 0.0) (seconds tick-dt))] s)))
```

## Modell

```python
MADE.extend(('history', 'gather', 'added', 'removed'))
TIMED = ['time-true', 'since-enter', 'debounce', 'pulse-rate']      # what counts in Duration; chapter 95 adds its own


@rule('STATE-03')
def timed_on_the_gpu(facts):
    """Where the model stops: a cell with a time in a body on the GPU, of an operator of this chapter or of a prev (NR-125)."""
    cells = [(node, node.items[0].text) for node, what in facts.notes.get('state-calls', []) if node.items[0].text in TIMED]
    for p in facts.notes.get('prevs', []):
        if p.start is not None and final_type(p.start, typing(facts)) in (DURATION, SHOW_TIME):
            cells.append((p.start, p.head))
    for node, head in cells:
        if reported(node, gpu_bodies(facts)):
            leave_open(facts, 'NR-125', f'{head} hält eine Zeit in einem GPU-Körper in Zeile {node.line}')
    return []
```
