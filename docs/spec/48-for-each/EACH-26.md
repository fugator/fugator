---
type: rule
id: EACH-26
title: "Ohne :key ist der Index der Schlüssel"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# EACH-26 Ohne `:key` ist der Index der Schlüssel

> Ohne `:key` ist der Index der Schlüssel.

Der erste Satz von Z2 ([[ADR-0052]]). Ein `prev` auf den Binder liest, was im vorigen Lauf am selben Index stand:

```fuga clean value=[0|0],[1|2],[2|3]
(let [t (+ (prev t -1) 1)]
  (for-each [x [(+ t 1) (+ t 2)]]
    (prev x 0)))
```

Über einen Pool ist der Index die Platznummer, und der Schlüssel ist der Platz mit seiner Generation ([[COLL-17]], [[EACH-14]]). Hier füllt `append` in jedem Tick einen Platz; ist der Pool voll, ersetzt das neue Element das älteste ([[COLL-26]]), und sein Zähler beginnt neu:

```fuga clean value=<1|_>,<2|1>,<1|2>,<2|1>
(let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring)) [1])]
  (for-each [p ps]
    (let [n (+ (prev n 0) 1)] n)))
```

Wann `check` ohne `:key` warnt, sagt [[COLL-57]].

Ohne `:key` gehört der Zustand zur Stelle in der Sammlung. Hier tauschen die beiden Werte in Tick 2 die Plätze; jeder Zähler bleibt an seinem Index (die zwei Beispiele kamen mit [[ADR-0080]] von [[EACH-25]]):

```fuga clean value=[5|7],[12|12],[19|17]
(let [t (+ (prev t -1) 1)]
  (for-each [x [(if (< t 1) 5 7) (if (< t 1) 7 5)]]
    (let [n (+ (prev n 0) x)] n)))
```

Mit `:key x` folgt der Zustand dem Wert:

```fuga clean value=[5|7],[14|10],[21|15]
(let [t (+ (prev t -1) 1)]
  (for-each [x [(if (< t 1) 5 7) (if (< t 1) 7 5)] :key x]
    (let [n (+ (prev n 0) x)] n)))
```

## Modell

Über einen Pool ist der Schlüssel der Platz mit seiner Generation ([[COLL-17]], [[EACH-14]]), ohne `:key` der Index, sonst der Wert hinter `:key`. Den rechnet der Prüfer mit den Namen des Elements, aber ohne dessen Ort: Zustand hat dieser Ausdruck nicht ([[COLL-58]]). Der Code kam mit [[ADR-0080]] von [[EACH-25]].

```python
def key_of(node, row, first, options, env, run):
    """The key of an element: over a pool its place and generation, else the value of :key, without :key the index."""
    position = row[0][0]
    if isinstance(first, Pool):
        return (position, first.fills.count(position))
    if ':key' not in options:
        return position
    return evaluate(options[':key'], bound(node, row, env, None, run), run)
```
