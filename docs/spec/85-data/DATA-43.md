---
type: rule
id: DATA-43
title: "`from-entries`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-43 `from-entries`

> `(from-entries ps)` ist die Map, die zu jedem Paar der Liste `ps` dessen ersten Teil als Schlüssel und dessen zweiten als Wert hält, in der Folge von `ps`.

Satz N96 aus Nachtrag 5, zu P22 ([[ADR-0112]]), die Umkehrung von `entries` ([[DATA-13]]).

```fuga clean value=2
(or-else (get (from-entries [(pair "rot" 5) (pair "blau" 2)]) "blau") 0)
```

```fuga clean value=["rot"|"blau"]
(keys (from-entries [(pair "rot" 5) (pair "blau" 2)]))
```

```fuga clean value=true
(let [m {"rot" 3 "blau" 2}] (= (from-entries (entries m)) m))
```

Damit wird aus einer Map, deren Einträge man gefiltert hat, wieder eine Map:

```fuga clean value=["rot"]
(keys (from-entries (filter (entries {"rot" 3 "blau" 2}) (fn [[k v]] (> v 2)))))
```

```fuga clean value=0
(count (entries (from-entries (list (Pair String Int)))))
```

```fuga finding=E-TYP-09@1
(count (entries (from-entries [1 2])))
```

Der erste Teil ist ein Schlüssel ([[DATA-08]]):

```fuga finding=E-TYP-02@1
(count (entries (from-entries [(pair 1.5 2)])))
```

## Modell

```python
FROM_ENTRIES = Signature('from-entries', [list_type(pair_of(K_T, V_T))], {}, map_of(K_T, V_T), {'k': K_T, 'v': V_T})
LIST_CALLS['from-entries'] = FROM_ENTRIES
library_calls('from-entries')


@typer('from-entries')
def type_from_entries(node, t):
    got = typed_data_call(node, t)
    if got != ANY:
        key(got.args[0], node, t)
    return got


@form('from-entries')
def eval_from_entries(node, env, run):
    (ps,) = library_values('from-entries', node, env, run)
    return MapValue(tuple({p.first: p.second for p in elements(ps, node)}.items()))    # the first place, the last value (DATA-44)
```
