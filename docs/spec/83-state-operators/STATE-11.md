---
type: rule
id: STATE-11
title: "`added`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-11 `added`

> `(added xs :key f)` ist die Liste der Elemente von `xs`, die bei der vorigen Aktivierung nicht darin waren, in der Folge von `xs`.

Satz N11 zu W1 ([[ADR-0113]]). `f` gibt zu einem Element seinen Schlüssel, wie an `retain` ([[FADE-42]]); welches Element dasselbe ist, sagt [[STATE-14]].

```fuga clean value=[],[],[4],[]
(let [t (+ (prev t 0) 1)]
  (added (if (< t 3) [1 2 3] [4 3 1]) :key (fn [x] x)))
```

In der Folge von `xs`, nicht in der der Schlüssel:

```fuga clean value=[],[9|7|8]
(let [t (+ (prev t 0) 1)]
  (added (if (< t 2) [1] [9 7 1 8]) :key (fn [x] x)))
```

Ein Element, das nach einer Pause wiederkommt, ist neu:

```fuga clean value=[],[],[2]
(let [t (+ (prev t 0) 1)]
  (added (if (= t 2) [1] [1 2]) :key (fn [x] x)))
```

Ändert sich ein Element, aber nicht sein Schlüssel, ist es dasselbe:

```fuga clean value=[],[]
(defrecord Gast (nr Int) (x Float))
(let [t (+ (prev t 0) 1)]
  (added (if (< t 2) [(Gast :nr 7 :x 0.0)] [(Gast :nr 7 :x 1.0)]) :key (fn [g] g.nr)))
```

Gibt der Schlüssel nach einem Swap einen anderen Typ, sagt E17, was mit der Zelle wird ([[SWAP-11]]):

```fuga clean open=shapes ticks=3
(let [xs (added [1] :key (fn [x] x))] xs)
;; === swap 2
(let [xs (added [1] :key (fn [x] "eins"))] xs)
```

## Modell

Die Zelle hält je Element sein Zeichen und seinen Wert: den Schlüssel und den Rang unter den Gleichen ([[STATE-14]]).

```python
def by_key(head):
    """The signature of an operator that compares a list with the previous one by the key of each element."""
    return Signature(head, [list_type(Con('a'))], {':key': (fn_type([Con('a')], Con('k')), None)}, list_type(Con('a')),
                     {'a': Con('a'), 'k': Con('k')})


def named_elements(xs, f, node, run):
    """Each element with what makes it the same one: its key and its rank among those with this key (STATE-14)."""
    keys = [f([x], run, node) for x in xs]
    return tuple(zip(zip(keys, ranked(keys)), xs))


def without(ones, others):
    """The elements of ones that are not among the others; before the first time there are none (STATE-08)."""
    return Items(x for name, x in ones if name not in [other for other, y in others])


def held_elements(now, before, run):
    """What the cell holds of these elements: the value of each as a cell takes it, beside that of the same element before (STATE-45)."""
    old = dict(before or ())
    return tuple((name, into_cell(x, old.get(name), run)) for name, x in now)


@state_operator(by_key('added'), 'hält die vorigen Elemente', keyed)
def step_added(before, node, run, xs, f):
    now = named_elements(xs, f, node, run)
    return without(now, now if before is None else before), held_elements(now, before, run)


HELD_TOO.update({'added': (3,), 'removed': (3,)})     # their cells hold what :key gives
```
