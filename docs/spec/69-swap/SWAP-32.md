---
type: rule
id: SWAP-32
title: "Womit die neuen Plätze eines Pools beginnen"
status: proposed
decisions:
  - "[[ADR-0138]]"
---
# SWAP-32 Womit die neuen Plätze eines Pools beginnen

> Macht ein Swap einen Pool mit `:init` größer, beginnt jeder neue Platz mit dem Wert, den `:init` in der neuen Fassung für ihn gibt.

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

Ein Platz, den ein bestätigter Swap weggenommen hat, ist neu, wenn ihn ein späterer wieder bringt. Hier sind es erst drei, dann zwei, dann vier:

```fuga clean value=<1|11|21>,<2|12|22>,<3|13>,<4|14|21|31>
(let [ps (for-each [p (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
;; === swap 2 confirm
(let [ps (for-each [p (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
;; === swap 3
(let [ps (for-each [p (prev ps (pool Int :capacity 4 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
```

Ob ein Rückgängig, das zu einem früheren Text zurückkehrt, den alten Wert aus den Ständen holt (N16 und N18 in `nd-abschluss.md`), sagt der Satz nicht; das gehört zum Kasten `probation` in [[69-swap]].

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

Der Startwert darf über Namen, Operatoren und Zweige zu seinem `pool` führen:

```fuga clean value=<1|2>,<2|3>,<3|4|3>,<4|5|4>
(defop gib [(p a)] -> a p)
(let [ps (for-each [p (prev ps (gib (pool Int :capacity 2 :domain :cpu :init (fn [i] i))))] (+ p 1))] ps)
;; === swap 2
(defop gib [(p a)] -> a p)
(let [ps (for-each [p (prev ps (gib (pool Int :capacity 3 :domain :cpu :init (fn [i] i))))] (+ p 1))] ps)
```

```fuga clean value=<0|1>,<0|1>,<0|1|2>
(let [voll (fn [i] i)
      a (pool Int :capacity 2 :domain :cpu :init voll)
      ps (prev ps (if true a (pool Int :capacity 2 :domain :cpu :init voll)))]
  ps)
;; === swap 2
(let [voll (fn [i] i)
      a (pool Int :capacity 3 :domain :cpu :init voll)
      ps (prev ps (if true a (pool Int :capacity 3 :domain :cpu :init voll)))]
  ps)
```

Oder über den Parameter, den ein `prev` in einem Operator liest:

```fuga clean value=<0|1>,<0|1>,<0|1|2>
(defop halte [(p a)] -> a (prev p p))
(halte (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))
;; === swap 2
(defop halte [(p a)] -> a (prev p p))
(halte (pool Int :capacity 3 :domain :cpu :init (fn [i] i)))
```

Auch ein `prev` ohne Namen liest eine Zelle ([[PREV-05]]):

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@5 value=<0|1>,<0|10>,<0|10|2>,<0|10|20>
(let [voll (fn [i] i)]
  (prev (for-each [p (pool Int :capacity 2 :domain :cpu :init voll)] (* 10 p)) (pool Int :capacity 2 :domain :cpu :init voll)))
;; === swap 2
(let [voll (fn [i] i)]
  (prev (for-each [p (pool Int :capacity 3 :domain :cpu :init voll)] (* 10 p)) (pool Int :capacity 3 :domain :cpu :init voll)))
```

Lesen zwei `prev` dieselbe Zelle mit verschiedenen Startwerten ([[PREV-04]]), findet jeder an einem neuen Platz den seinen, so wie im ersten Tick an allen:

```fuga finding=W-HINWEIS-02@2,W-HINWEIS-02@6 value=<0|10>,<0|1>,<0|1|20>,<0|1|2>
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))
      qs (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))]
  qs)
;; === swap 2
(let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] i)))
      qs (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] (* 10 i))))]
  qs)
```

Kommt ein zweiter Swap, bevor ein `prev` den neuen Platz liest, zählt der zweite. Hier rechnet der Zweig im dritten Tick nicht; der erste Swap macht aus 1 Platz 3, und der zweite lässt das `:init` weg, also bleiben die beiden neuen leer:

```fuga clean value=1,1,0,1,1
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] 5)))] (count ps))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] 5)))] (count ps))))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 3 :domain :cpu))] (count ps))))
```

Fällt so ein Platz wieder weg, geht in einer exakten Island nichts verloren ([[SWAP-30]]), denn einen Wert hatte er noch nicht; der zweite Swap braucht keine Bestätigung. `main` liest einen Tick später:

```fuga clean value=0,1,1,0,2
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] 5)))] (count ps))) -> n)))
(port a n)
;; === swap 2
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 4 :domain :cpu :init (fn [i] 5)))] (count ps))) -> n)))
(port a n)
;; === swap 3
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] 5)))] (count ps))) -> n)))
(port a n)
```

Kann der Pool der Zelle aus mehreren `pool` mit verschiedenem `:init` kommen, liest kein `prev` die Zelle, oder ist der Startwert kein frischer Pool, sondern einer, den das Programm schon geändert hat, hält das Modell an (Kasten `shapes` in [[69-swap]]):

```fuga clean open=shapes ticks=3
(let [ps (prev ps (if true (pool Int :capacity 2 :domain :cpu :init (fn [i] i)) (pool Int :capacity 2 :domain :cpu)))] ps)
;; === swap 2
(let [ps (prev ps (if true (pool Int :capacity 3 :domain :cpu :init (fn [i] i)) (pool Int :capacity 3 :domain :cpu)))] ps)
```

```fuga clean open=shapes ticks=3
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))] (every-when (= 1 2) ps))
;; === swap 2
(let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] i)))] (every-when (= 1 2) ps))
```

```fuga clean open=shapes ticks=3
(let [ps (prev ps (filter (pool Int :capacity 2 :domain :cpu :init (fn [i] i)) (fn [p] (< p 1))))] ps)
;; === swap 2
(let [ps (prev ps (filter (pool Int :capacity 3 :domain :cpu :init (fn [i] i)) (fn [p] (< p 1))))] ps)
```

```fuga clean open=shapes ticks=3
(let [ps (prev ps (append (pool Int :capacity 2 :domain :cpu :overflow :ring :init (fn [i] i)) [7]))] ps)
;; === swap 2
(let [ps (prev ps (append (pool Int :capacity 3 :domain :cpu :overflow :ring :init (fn [i] i)) [7]))] ps)
```

```fuga clean open=shapes ticks=3
(let [ps (prev ps (for-each [p (pool Int :capacity 2 :domain :cpu :init (fn [i] i))] (* 2 p)))] ps)
;; === swap 2
(let [ps (prev ps (for-each [p (pool Int :capacity 3 :domain :cpu :init (fn [i] i))] (* 2 p)))] ps)
```

```fuga clean open=shapes ticks=3
(defop halte [(p a)] -> a (prev p p))
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))] (halte ps))
;; === swap 2
(defop halte [(p a)] -> a (prev p p))
(let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] i)))] (halte ps))
```

```fuga clean open=shapes ticks=3
(defop halte [(p a)] -> a (prev p p))
(halte (every-when (= 1 1) (pool Int :capacity 2 :domain :cpu :init (fn [i] i))))
;; === swap 2
(defop halte [(p a)] -> a (prev p p))
(halte (every-when (= 1 1) (pool Int :capacity 3 :domain :cpu :init (fn [i] i))))
```

Ebenso, wenn ein zweiter `prev` mit einem Pool anderer Größe beginnt:

```fuga finding=W-HINWEIS-02@2,W-HINWEIS-02@6 open=shapes ticks=3
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))
      qs (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))]
  qs)
;; === swap 2
(let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] i)))
      qs (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))]
  qs)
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
