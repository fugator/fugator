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

`time-true`, `since-enter`, `debounce` und `pulse-rate` zählen in `Duration`, und die ist kein Texel-Typ ([[RASTER-31]]). Was eine Zelle in einem GPU-Körper tragen darf, sagt das Modell noch nicht; es hält dort an (Kasten `texel-types` in [[64-collections]]). Wer je Teilchen Zeit braucht, zählt `(seconds tick-dt)` in einem `Float`.

```fuga clean open=texel-types
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (seconds (time-true (< 0.0 p)))))
```

```fuga clean open=texel-types
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (debounce p 0.1)))
```

## Modell

```python
MADE.extend(('history', 'gather', 'added', 'removed'))
TIMED = ('time-true', 'since-enter', 'debounce', 'pulse-rate')      # what counts in Duration


def timed_on_the_gpu(facts):
    """Where the model stops: a cell with a Duration in a body on the GPU (box texel-types in 64-collections)."""
    for node, what in facts.notes.get('state-calls', []):
        if node.items[0].text in TIMED and reported(node, gpu_bodies(facts)):
            leave_open(facts, 'texel-types', f'{node.items[0].text} in einem GPU-Körper in Zeile {node.line}')


AFTER.append(timed_on_the_gpu)
```
