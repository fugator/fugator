---
type: rule
id: DATA-41
title: "`put`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-41 `put`

> `(put m k v)` ist die Map `m` mit dem Wert `v` zum Schlüssel `k`, am Platz, den `k` in `m` hat, und sonst am Ende.

Satz N93 aus Nachtrag 5, Antwort A auf Karte 8 ([[ADR-0112]]). Eine Punktetafel, auf der Ben einen Punkt macht: Seine Zeile bleibt, wo sie ist.

```pycon
>>> run_program(read('''
... (defop tafel [(m (Map String Int))] -> String
...   (join (for-each [[name n] (entries m)] (format "{} {}" name n)) ", "))
... (tafel (put {"Ben" 7 "Cem" 31} "Ben" 9))'''), 1)
['Ben 9, Cem 31']
```

```fuga clean value=[5|2]
(values (put {"rot" 3 "blau" 2} "rot" 5))
```

```fuga clean value=["rot"|"blau"|"gelb"]
(keys (put {"rot" 3 "blau" 2} "gelb" 1))
```

`m` selbst ändert sich nicht, wie kein Wert:

```fuga clean value=3
(let [m {"rot" 3} neu (put m "rot" 5)] (or-else (get m "rot") 0))
```

Zwei Maps zusammen, die zweite gilt:

```fuga clean value=[1|5|6]
(values (fold {"a" 1 "b" 2} (entries {"b" 5 "c" 6}) (fn [m [k v]] (put m k v))))
```

Über die Ticks zählt so ein Programm, was es sieht:

```fuga clean value=1,2,3
(let [m (put (prev m {"n" 0}) "n" (+ (or-else (get (prev m {"n" 0}) "n") 0) 1))] (or-else (get m "n") 0))
```

Schlüssel und Wert haben die Typen der Map; eine Zahl ohne Punkt neben `Float` ist eine `Float` ([[NUM-08]]), und an einer leeren Map legen sie den Typ fest ([[TYPE-13]]):

```fuga clean value=2.0
(or-else (get (put {"a" 1.0} "a" 2) "a") 0.0)
```

```fuga clean value=1
(count (entries (put {} "a" 1)))
```

```fuga finding=E-TYP-09@1
(count (entries (put {"a" 1} "a" "x")))
```

```fuga finding=E-TYP-09@1
(count (entries (put {"a" 1} 1 1)))
```

Einen Platz in einer Liste setzt `set-at` ([[DATA-31]]):

```fuga finding=E-TYP-09@1
(count (put [1 2] 0 5))
```

## Modell

```python
data_signature('put', [map_of(K_T, V_T), K_T, V_T], map_of(K_T, V_T))


@form('put')
def eval_put(node, env, run):
    m, k, v = library_values('put', node, env, run)
    return MapValue(tuple({**dict(m.entries), k: v}.items()))    # a dict keeps the place of a key it has
```
