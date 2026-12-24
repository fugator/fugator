---
type: rule
id: DATA-03
title: "Die Teile eines Paars"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-03 Die Teile eines Paars

> Die Teile eines Paars sind seine Felder `first` und `second`.

Satz N25, die Antwort A auf Karte 1 ([[ADR-0112]]).

```fuga clean value=1
(let [p (pair "a" 1)] p.second)
```

```fuga clean value="a"
(let [p (pair "a" 1)] p.first)
```

Ein anderes Feld hat ein Paar nicht ([[REC-04]]):

```fuga finding=E-TYP-11@1
(let [p (pair "a" 1)] p.third)
```

`first` und `second` sind hier Namen von Feldern. Der Operator `first` nimmt weiter eine Liste ([[LIB-46]]):

```fuga finding=E-TYP-07@1
(first (pair 1 2))
```

Ein Paar mit einer Liste darin hat keine feste Größe, wie ein Record mit einer Liste. Ein GPU-Körper liest deshalb kein Feld, in dem ein solches Paar steht ([[GPU-28]]):

```fuga finding=E-GPU-03@4 size=2x1
(defrecord Spur (messung (Pair Int (List Float))) (dicke Float))
(let [s (Spur :messung (pair 1 [0.5]) :dicke 1.0)]
  (generate (rel 1.0) (fn [p]
    (let [m s.messung] s.dicke))))
```

Ein Pool trägt kein Paar, auch keines aus zwei Zahlen, denn ein Paar ist kein Texel-Typ, kein Enum und kein Record ([[COLL-73]]); ebenso wenig ist es ein Texel ([[RASTER-90]]). Der Ausweg ist ein Record mit zwei Feldern:

```fuga finding=E-TYP-09@1
(count (pool (Pair Float (List Float)) :capacity 2 :domain :cpu))
```

```fuga finding=E-TYP-09@1
(count (pool (Pair Int Int) :capacity 2 :domain :cpu))
```

```fuga finding=E-TYP-09@2
(defrecord Treffer (stelle (Pair Int Int)))
(count (pool Treffer :capacity 2 :domain :cpu))
```

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (pair 1 2)))
```

## Modell

```python
PAIR_FIELDS = ('first', 'second')


FIELD_TYPES.append(lambda whole, name, node, t: whole.args[PAIR_FIELDS.index(name)] if whole.name == 'Pair' and name in PAIR_FIELDS else None)
FIELDS.append(lambda value, name, run: getattr(value, name) if isinstance(value, PairValue) else None)
HOLDERS.append(lambda typ, t: typ.args if typ.name == 'Pair' else None)
```
