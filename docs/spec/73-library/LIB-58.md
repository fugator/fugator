---
type: rule
id: LIB-58
title: "`StrokeId`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-58 `StrokeId`

> `StrokeId` ist ein Typ der Bibliothek mit `=`, ohne Literal, als Schlüssel brauchbar wie `Id`.

Satz N72 zu P17 ([[ADR-0088]]), wie `Id` (`kern.md` 4.6). Seine Werte kommen vom Stift; woher, sagt das Paket „Quellen und Drehbuch“.

```fuga clean value=()
(defrecord S (id StrokeId))
(derive Eq S)
(nothing)
```

Ein Literal ist kein `StrokeId`:

```fuga finding=E-TYP-09@2
(defrecord S (id StrokeId))
(let [s (S :id 3)] (= s.id s.id))
```

`=` vergleicht zwei `StrokeId`:

```fuga clean value=()
(defrecord S (id StrokeId))
(defop gleich [(a S) (b S)] -> Bool (= a.id b.id))
(nothing)
```

Eine `StrokeId` ist ein Schlüssel ([[EACH-21]]); den Hinweis gibt es, weil der Körper keinen Zustand hat und nichts darin je Element stehen bleibt ([[COLL-56]]):

```fuga finding=W-HINWEIS-01@3 value=0
(defrecord S (id StrokeId))
(defop zaehle [(xs (List S))] -> Int
  (count (for-each [s xs :key s.id] 1)))
(zaehle [])
```

## Modell

```python
LIBRARY_TYPES['StrokeId'] = Con('StrokeId')
EQUAL.add('StrokeId')
KEYS.append(lambda typ, t: True if typ == Con('StrokeId') else None)
```
