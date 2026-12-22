---
type: rule
id: GPU-71
title: "readback eines Pools gibt eine Liste"
status: proposed
decisions:
  - "[[ADR-0129]]"
---
# GPU-71 readback eines Pools gibt eine Liste

> `readback` eines Pools auf der GPU gibt die Liste seiner lebenden Elemente in der Reihenfolge ihrer Plätze.

Satz N3 ([[ADR-0129]]), Karte zu [[NR-78]]. Lebend sind die Elemente der belegten Plätze, die auch ein Aggregat nimmt ([[GPU-61]]). Belegt sind hier die Plätze 0 (1.0) und 2 (2.5) von vieren; im ersten Tick gilt der Startwert, danach kommt der Pool des Ticks davor ([[GPU-57]]):

```fuga finding=W-HINWEIS-11@3 value=[],[1.0|2.5]
(let [ps (filter (pool Float :capacity 4 :init (fn [i] (if (= i 0) 1.0 (if (= i 2) 2.5 0.0))))
                 (fn [x] (< 0.5 x)))]
  (readback ps []))
```

Die Liste rechnet auf der CPU wie jede andere, und ihre Länge folgt der Zahl der lebenden Elemente:

```fuga finding=W-HINWEIS-11@3 value=0.0,3.5
(let [ps (filter (pool Float :capacity 4 :init (fn [i] (if (= i 0) 1.0 (if (= i 2) 2.5 0.0))))
                 (fn [x] (< 0.5 x)))]
  (sum (readback ps (list Float))))
```

Die Reihenfolge ist die der Plätze, nicht die der Belegung. Der Ring hat drei Plätze, von Anfang an belegt, und die 7 belegt den Platz des ältesten neu, den ersten:

```fuga finding=W-HINWEIS-11@2 value=[],[7|1|2]
(let [ps (append (pool Int :capacity 3 :overflow :ring :init (fn [i] i)) [7])]
  (readback ps []))
```

Auch ein Pool aus Records kommt so zurück, und `:delay k` zählt wie bei jedem `readback` ([[GPU-55]]):

```fuga finding=W-HINWEIS-11@3 value=0.0,0.0,3.0
(defrecord Teil (x Float) (alter Float))
(let [ps (pool Teil :capacity 2 :init (fn [i] (Teil :x 1.5 :alter 0.0)))
      ts (readback ps [] :delay 2)]
  (sum (for-each [t ts] t.x)))
```

Der Startwert ist eine Liste desselben Typs. Ein anderer passt nicht; den Befund dafür nennt kein Satz, und das Modell hält an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga finding=W-HINWEIS-11@1 open=raster-signatures
(readback (pool Float :capacity 2) 0.0)
```

```fuga finding=W-HINWEIS-11@1 open=raster-signatures
(readback (pool Float :capacity 2) [1])
```

Auf einen Pool, den der Text erst danach bindet, blickt es zurück wie `prev` ([[GPU-49]]):

```fuga finding=W-HINWEIS-11@1 value=[],[1.0|1.0]
(let [xs (readback ps [])
      ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  xs)
```

```fuga finding=W-HINWEIS-11@1 open=raster-signatures
(let [xs (readback ps [1])
      ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  xs)
```

Ein Pool auf der CPU liegt nicht auf der GPU; dort hält das Modell am selben Kasten an, ebenso, wo der Text nicht zeigt, wo ein Pool liegt:

```fuga clean open=raster-signatures
(readback (pool Float :capacity 2 :domain :cpu) [])
```

```fuga clean open=raster-signatures
(let [ps (pool Float :capacity 2)
      f (fn [] ps)]
  (readback (f) []))
```

## Modell

```python
@rule('GPU-71')
def pool_read_back(facts):
    """The start value is a list of the elements of the pool; where the checker does not see that, or not that the pool
    lies on the GPU, the model stops."""
    t = typing(facts)
    for node in facts.notes.get('readbacks', []):
        g, start, _ = readback_parts(node)
        pool = pool_type(g, facts, t)
        if pool is not None and start is not None and (
                shown(g, facts) != 'pool' or not unify(t.types[start.path], Con('List', pool.args), [])):
            leave_open(facts, 'raster-signatures', f'readback in Zeile {node.line} liest einen Pool zurück')
    yield from ()


def pool_type(g, facts, t):
    """The type of what a readback reads, where it is a pool; None elsewhere. It looks at a later name as at an earlier one."""
    e = bound_expression(g, facts) if is_name(g) else None
    for place in [g] + [e] * (e is not None):
        typ = seen(t.types.get(place.path, ANY), t)
        if isinstance(typ, Con) and typ.name == 'Pool':
            return typ
    return None
```
