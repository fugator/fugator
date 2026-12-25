---
type: rule
id: STATE-12
title: "`removed`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-12 `removed`

> `(removed xs :key f)` ist die Liste der Elemente, die bei der vorigen Aktivierung in `xs` waren und jetzt fehlen, mit ihren letzten Werten und in ihrer vorigen Folge.

Satz N12 zu W1 ([[ADR-0113]]), aus E7: „`(removed xs schlüssel)` für Elemente (mit letzten Werten)“. Ein Element steht nur in dem Tick darin, in dem es fehlt; wer es länger braucht, nimmt `retain`.

```fuga clean value=[],[],[2],[]
(let [t (+ (prev t 0) 1)]
  (removed (if (< t 3) [1 2 3] [4 3 1]) :key (fn [x] x)))
```

In ihrer vorigen Folge:

```fuga clean value=[],[9|7|8]
(let [t (+ (prev t 0) 1)]
  (removed (if (< t 2) [9 7 1 8] [1]) :key (fn [x] x)))
```

Mit ihren letzten Werten: Der Gast 7 steht in Tick 2 bei 1.0 und ist in Tick 3 weg.

```fuga clean value=[],[],[1.0],[]
(defrecord Gast (nr Int) (x Float))
(let [t (+ (prev t 0) 1)
      gaeste (if (= t 1) [(Gast :nr 7 :x 0.0)] (if (= t 2) [(Gast :nr 7 :x 1.0)] (list Gast)))]
  (for-each [g (removed gaeste :key (fn [g] g.nr))] g.x))
```

Gibt der Schlüssel nach einem Swap einen anderen Typ, gilt dasselbe wie bei `added` ([[STATE-11]]):

```fuga clean open=shapes ticks=3
(let [xs (removed [1] :key (fn [x] x))] xs)
;; === swap 2
(let [xs (removed [1] :key (fn [x] "eins"))] xs)
```

Der letzte Wert ist der letzte endliche ([[STATE-45]]): In Tick 2 steht der Gast bei NaN, in Tick 3 ist er weg.

```fuga clean value=[],[],[1.0],[]
(defrecord Gast (nr Int) (x Float))
(let [t (+ (prev t 0) 1)
      gaeste (if (< t 3) [(Gast :nr 7 :x (if (= t 2) (/ 0.0 0.0) 1.0))] (list Gast))]
  (for-each [g (removed gaeste :key (fn [g] g.nr))] g.x))
```

## Modell

```python
@state_operator(by_key('removed'), 'hält die vorigen Elemente', keyed)
def step_removed(before, node, run, xs, f):
    now = named_elements(xs, f, node, run)
    return Items(from_cell(x) for x in without(before or (), now)), held_elements(now, before, run)
```
