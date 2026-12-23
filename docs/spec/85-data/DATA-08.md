---
type: rule
id: DATA-08
title: "Der Typ `Map`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-08 Der Typ `Map`

> `(Map K V)` ist der Typ einer Map von Schlüsseln aus `K` zu Werten aus `V`; ist `K` nach [[EACH-21]], [[EACH-24]] und [[LIB-58]] kein Schlüssel, ist es `E-TYP-02`.

Satz N29 zu P8 ([[ADR-0112]]).

```fuga clean value=2
(defop wert [(m (Map String Int)) (k String)] -> Int (or-else (get m k) 0))
(wert {"a" 1 "b" 2} "b")
```

Schlüssel sind `Int`, `String`, `Id`, `StrokeId` und Enums aus Schlüsseln, wie am `:key` eines `for-each`. Alles andere ist `E-TYP-02`, ob der Typ geschrieben steht oder sich aus den Werten ergibt:

```fuga finding=E-TYP-02@1
(defop leer [(m (Map Float Int))] -> Int 0)
1
```

```fuga finding=E-TYP-02@1
(let [m {1.5 "a"}] 1)
```

Ein Keyword ist kein Schlüssel ([[EACH-22]]); man schreibt `{"a" 1}` oder nimmt ein Enum:

```fuga finding=E-TYP-02@1
(let [m {:a 1}] 1)
```

```fuga clean value=2
(defenum Zone (Foyer) (Bar))
(or-else (get {(Foyer) 1 (Bar) 2} (Bar)) 0)
```

Ob ein Enum aus Schlüsseln besteht, sagen seine Payloads, auch wenn es erst nach dem Typ steht:

```fuga clean value=5
(defrecord Pult (licht (Map Zone Int)))
(defenum Zone (Foyer) (Tisch Int))
(let [p (Pult :licht {(Tisch 2) 5})] (or-else (get p.licht (Tisch 2)) 0))
```

```fuga finding=E-TYP-02@1
(defrecord Pult (licht (Map Zone Int)))
(defenum Zone (Foyer) (Hoehe Float))
1
```

Auch ein Typ, für den eine Typvariable steht, ist nach dem Satz keiner:

```fuga finding=E-TYP-02@1
(defop leer [(m (Map k Int))] -> Int 0)
1
```

Der Typ nennt immer beides, Schlüssel und Wert. Mit nur einem Typ dahinter ist `Map` keiner, den das Modell kennt:

```fuga clean open=library
(defop leer [(m (Map Int))] -> Int 0)
1
```

Eine Map ist ein Wert der CPU: Sie steht in einem `prev` wie eine Liste (Z3). In einem GPU-Körper ist sie ein Fehler ([[GPU-41]]), und ein Pool trägt sie nicht, denn sie hat keine feste Größe ([[COLL-15]]):

```fuga clean value=1,2,3
(let [n (+ (prev n 0) 1)
      m {"n" n}
      vorher (prev m {"n" 0})]
  (+ 1 (or-else (get vorher "n") 0)))
```

```fuga finding=E-TYP-09@1
(count (pool (Map Int Int) :capacity 2 :domain :cpu))
```

Ein Typ enthält sich selbst nur in einer Liste ([[TYPE-11]]), nicht in einer Map (Z5):

```fuga finding=E-TYP-15@1
(defrecord Ort (nachbarn (Map String Ort)))
1
```

```fuga clean value=1
(defrecord Ort (nachbarn (Map String (List Ort))))
1
```

Ebenso wenig in einem Paar, gleich an welcher Stelle:

```fuga finding=E-TYP-15@1
(defrecord Ort (ziel (Pair Ort Float)))
1
```

## Modell

```python
WITH_TWO_TYPES.append('Map')


def key_written(typ, node, t):
    """The first type of a Map is a key: asked once the payloads of the enums are known (EACH-21)."""
    if typ.name == 'Map':
        t.soon(lambda: key(typ.args[0], node, t), lambda: 'payloads' in t.facts.notes)


WRITTEN.append(key_written)
```
