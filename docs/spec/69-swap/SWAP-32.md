---
type: rule
id: SWAP-32
title: "Womit die neuen Plätze eines Pools beginnen"
status: proposed
decisions:
  - "[[ADR-0138]]"
---
# SWAP-32 Womit die neuen Plätze eines Pools beginnen

> Macht ein Swap einen Pool größer, beginnt jeder neue Platz mit dem Wert, den `:init` in der neuen Fassung für ihn gibt.

Der Satz aus [[ADR-0138]]; er beantwortet [[NR-205]]. Die alten Plätze bleiben, wie sie sind ([[SWAP-28]]). Der Schwarm im Kleinen: Drei Zahlen zählen weiter, und die zwei neuen beginnen wie in einem frischen Pool:

```fuga clean value=<1|11|21>,<2|12|22>,<3|13|23>,<4|14|24|31|41>,<5|15|25|32|42>
(let [ps (for-each [p (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
;; === swap 3
(let [ps (for-each [p (prev ps (pool Int :capacity 5 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
```

Ein alter Platz, den das Programm geleert hat, bleibt leer. Nur die neuen sind voll, auch wenn sie niemand angehängt hat:

```fuga clean value=<0|1|2>,<0|_|2>,<0|_|2>,<0|_|2|3|4>
(let [t (+ (prev t 0) 1)
      ps (filter (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] i))) (fn [p] (if (= t 2) (not (= p 1)) true)))]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (filter (prev ps (pool Int :capacity 5 :domain :cpu :init (fn [i] i))) (fn [p] (if (= t 2) (not (= p 1)) true)))]
  ps)
```

Der Zustand eines Elements an einem neuen Platz beginnt neu, und `(entered?)` ist dort wahr ([[ZS-27]]):

```fuga clean value=<11|11>,<2|2>,<3|3>,<4|4|11|11>,<5|5|2|2>
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))]
  (for-each [p ps] (let [n (+ (prev n 0) 1)] (if (entered?) (+ n 10) n))))
;; === swap 3
(let [ps (prev ps (pool Int :capacity 4 :domain :cpu :init (fn [i] i)))]
  (for-each [p ps] (let [n (+ (prev n 0) 1)] (if (entered?) (+ n 10) n))))
```

Die neuen Plätze sind nach den alten belegt, in ihrer Reihenfolge; danach ersetzt `:overflow :ring` ([[COLL-26]]):

```fuga clean value=<10|1>,<10|20>,<30|20>,<30|40|2|3>,<50|40|2|3>,<50|40|60|3>,<50|40|60|70>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring :init (fn [i] i))) [(* 10 t)])]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 4 :domain :cpu :overflow :ring :init (fn [i] i))) [(* 10 t)])]
  ps)
```

Es gilt das `:init` der neuen Fassung, und nur für die neuen Plätze; an den alten wirkt ein geänderter Startwert nicht (kern 4.2 Nr. 5):

```fuga clean value=<0|10>,<0|10>,<0|10|200|300>
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))] ps)
;; === swap 2
(let [ps (prev ps (pool Int :capacity 4 :domain :cpu :init (fn [i] (* 100 i))))] ps)
```

Das gilt auch, wenn erst die neue Fassung ein `:init` hat. Lässt sie es weg, sind die neuen Plätze leer ([[COLL-14]]):

```fuga clean value=<1|_>,<1|2>,<1|2|20|30>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t])]
  ps)
;; === swap 2
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 4 :domain :cpu :init (fn [i] (* 10 i)))) [t])]
  ps)
```

```fuga clean value=<0|10>,<0|10>,<0|10|_|_>
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))] ps)
;; === swap 2
(let [ps (prev ps (pool Int :capacity 4 :domain :cpu))] ps)
```

Ein Platz, den ein Swap weggenommen hat, ist neu, wenn ihn ein späterer wieder bringt:

```fuga clean value=<1|11|21>,<2|12|22>,<3|13>,<4|14|21>
(let [ps (for-each [p (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
;; === swap 2 confirm
(let [ps (for-each [p (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
;; === swap 3
(let [ps (for-each [p (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
```

`:init` ist der Startwert jedes Platzes (kern 4.2 Nr. 2), und ein Startwert wird gerechnet, wenn ein Leser keinen vorigen Wert findet ([[PREV-06]]). Was `:init` liest, liest es also in dem Tick, in dem ein `prev` den neuen Platz zum ersten Mal liest. Hier ist das der Tick nach dem Swap:

```fuga clean value=<10>,<10>,<10>,<10|41|42>,<10|41|42>
(let [t (+ (prev t 0) 1)
      ps (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] (+ (* 10 t) i))))]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] (+ (* 10 t) i))))]
  ps)
```

Und hier einer später, weil der Zweig im dritten Tick nicht rechnet:

```fuga clean value=101,102,0,504,506
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (for-each [p (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] (* 100 t))))] (+ p 1))]
      (fold 0 ps (fn [a p] (+ a p))))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (for-each [p (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 100 t))))] (+ p 1))]
      (fold 0 ps (fn [a p] (+ a p))))))
```

## Modell

Der Swap legt in jeden neuen Platz `AWAITED`, wenn die neue Fassung ein `:init` hat. Liest ein `prev` die Zelle, holt es sich dort, was sein Startwert hat, denn der Startwert ist ein frischer Pool der neuen Fassung (`begun`).

```python
AWAITED = Empty()                     # what a new place holds until a prev reads it


def begins_as_made(cell, side, n):
    """Does each prev that reads a cell begin with a pool of n places just as its pool form makes it, which it reaches
    over names, choices and operators?"""
    ways, pools = [], []
    for p in side.facts.notes.get('prevs', []):
        if p.place == site(cell) or p.target and p.target.binding and names_cell(cell, [p.target.binding], side):
            pools += pool_sources(side.nodes[p.place].items[2], calls_around(cell), side, ways)
    changing = ('append', 'filter', 'for-each', 'prev', 'every-when')
    return ({places_in(written_pool(*x, side).size) for x in pools} == {n}
            and not any(built_in(side.nodes[place], side.facts) in changing for place, calls in ways))


def begun(original):
    """A prev that finds new places in a pool takes over what its start value has there, filled after the others."""
    def eval_prev(node, env, run):
        pool = original(node, env, run)
        if not isinstance(pool, Pool) or all(v is not AWAITED for v in pool.places):
            return pool
        start = evaluate(node.items[2], env, run).places
        new = tuple(i for i, v in enumerate(pool.places) if v is AWAITED and start[i] is not EMPTY)
        return Pool(tuple(s if v is AWAITED else v for v, s in zip(pool.places, start)), pool.fills + new, pool.filled + new, pool.ring)
    return eval_prev


FORMS['prev'] = begun(FORMS['prev'])
```
