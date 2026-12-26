---
type: rule
id: SWAP-31
title: "Welche Plätze ein kleinerer Pool behält"
status: interpretation
source: "Auslegung von N15 Punkt 1 in `nd-abschluss.md`: Verloren gehen können nur Plätze jenseits der kleineren Kapazität"
---
# SWAP-31 Welche Plätze ein kleinerer Pool behält

> Wird die Kapazität eines Pools kleiner, fallen die Plätze jenseits der neuen weg, und die übrigen bleiben.

Kein entschiedener Text sagt das als Satz. N15 Punkt 1 nennt als möglichen Verlust „belegte Plätze jenseits einer kleineren Kapazität“ (`nd-abschluss.md`); was vor der Grenze liegt, ist danach kein Verlust. Hier bleiben die ersten zwei Plätze mit ihren Werten, und `:overflow :ring` ersetzt weiter den ältesten:

```fuga clean value=<1|_|_>,<1|2|_>,<1|2|3>,<4|2>,<4|5>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 3 :domain :cpu :overflow :ring)) [t])]
  ps)
;; === swap 3 confirm
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring)) [t])]
  ps)
```

Es rückt nichts nach: Ein Element hinter der Grenze fällt weg, auch wenn davor ein Platz frei ist. Hier steht nach Tick 3 nur Platz 2 mit der 3 im Pool:

```fuga clean value=<1|_|_>,<1|2|_>,<_|_|3>,<4|_>
(let [t (+ (prev t 0) 1)
      ps (filter (append (prev ps (pool Int :capacity 3 :domain :cpu)) [t]) (fn [x] (if (< t 3) true (= x t))))]
  ps)
;; === swap 3 confirm
(let [t (+ (prev t 0) 1)
      ps (filter (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t]) (fn [x] (if (< t 3) true (= x t))))]
  ps)
```

Wächst der Pool später wieder, hier auf drei Plätze, sind die neuen leer, und was dann dort hinkommt, beginnt neu ([[COLL-24]]); Platz 0 zählt durch:

```fuga clean value=<1|_>,<2|1>,<3>,<4|1|_>,<5|2|1>
(let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [1])]
  (for-each [p ps] (let [n (+ (prev n 0) 1)] n)))
;; === swap 2 confirm
(let [ps (append (prev ps (pool Int :capacity 1 :domain :cpu)) [1])]
  (for-each [p ps] (let [n (+ (prev n 0) 1)] n)))
;; === swap 3
(let [ps (append (prev ps (pool Int :capacity 3 :domain :cpu)) [1])]
  (for-each [p ps] (let [n (+ (prev n 0) 1)] n)))
```

Null Plätze sind auch eine Kapazität, und eine unter null zählt wie null ([[COLL-63]]):

```fuga clean value=<1>,<1>,<>,<>
(let [ps (append (prev ps (pool Int :capacity 1 :domain :cpu)) [1])] ps)
;; === swap 2 confirm
(let [ps (append (prev ps (pool Int :capacity -1 :domain :cpu)) [1])] ps)
```

## Modell

```python
def cut(pool, n, more, ring):
    """A pool with this many places, a ring or none: those it had, as far as they go, and then places that hold this."""
    places = pool.places[:n] + (more,) * (n - len(pool.places))
    return replace(pool, places=places, filled=tuple(i for i in pool.filled if i < n), ring=ring)
```
