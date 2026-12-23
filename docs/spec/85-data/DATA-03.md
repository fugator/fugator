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

Ein Paar trägt, was seine Teile tragen, wie ein Record: Mit einer Liste darin hat es keine feste Größe, und ein Pool nimmt es nicht ([[COLL-15]]).

```fuga finding=E-TYP-09@1
(count (pool (Pair Float (List Float)) :capacity 2 :domain :cpu))
```

## Modell

```python
PAIR_FIELDS = ('first', 'second')


FIELD_TYPES.append(lambda whole, name, node, t: whole.args[PAIR_FIELDS.index(name)] if whole.name == 'Pair' and name in PAIR_FIELDS else None)
FIELDS.append(lambda value, name, run: getattr(value, name) if isinstance(value, PairValue) else None)
PARTS.append(lambda typ, t: list(typ.args) if typ.name == 'Pair' else None)
```
