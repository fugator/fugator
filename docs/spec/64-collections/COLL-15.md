---
type: rule
id: COLL-15
title: "Ein Pool trägt Werte fester Größe"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0063]]"
implementation: "`eval_pool` in [[COLL-14]] und `pool_of` in [[48-for-each]]; den Befund findet `fixed_size` in [[54-types]], und [[TYPE-04]] gibt ihn"
---
# COLL-15 Ein Pool trägt Werte fester Größe

> Ein Pool trägt Werte fester Größe: im GPU-Pool Texel-Typen und Records daraus, im CPU-Pool auch `Id`.

N21 ([[ADR-0052]], Karte zu P8). Ein `for-each` mit einer Zahl im Körper ergibt einen Pool von Zahlen mit derselben Belegung ([[COLL-16]]). Im Dokument stand ein Pool aus Records, an Platz 0 mit `age` 1.0 und an Platz 2 mit 2.5, und `(sum (for-each [p ps] p.age))` ergab 3.5. Mit Zahlen heißt es so:

```fuga clean value=<1.0|_|2.5>
(let [ps (filter (append (pool Float :capacity 3 :domain :cpu) [1.0 0.0 2.5])
                 (fn [p] (< 0.0 p)))]
  (for-each [p ps] p))
```

```fuga clean value=3.5
(let [ps (filter (append (pool Float :capacity 3 :domain :cpu) [1.0 0.0 2.5])
                 (fn [p] (< 0.0 p)))]
  (sum (for-each [p ps] p)))
```

Mit Records, wie im Dokument, ist der Wert ebenso 3.5:

```fuga clean value=3.5
(defrecord P (age Float))
(let [ps (filter (append (pool P :capacity 3 :domain :cpu) [(P :age 1.0) (P :age 0.0) (P :age 2.5)])
                 (fn [p] (< 0.0 p.age)))]
  (sum (for-each [p ps] p.age)))
```

Eine Liste hat keine feste Größe. Über einen Pool ist das Ergebnis eines `for-each` ein Pool ([[EACH-03]]); mit einer Liste im Körper ist das ein Fehler, `E-TYP-09`. Den Code nennt der Satz nicht; er ist eine Lesart ([[ADR-0063]]):

```fuga finding=E-TYP-09@1
(for-each [p (append (pool Int :capacity 2 :domain :cpu) [1])] [p p])
```

Ein Record mit einer Liste im Feld ist kein Record aus Texel-Typen, und ein Enum mit einer Liste im Payload hat keine feste Größe; auch das ist `E-TYP-09`:

```fuga finding=E-TYP-09@2
(defrecord R (xs (List Int)))
(count (append (pool R :capacity 2 :domain :cpu) [(R :xs (list 1))]))
```

```fuga finding=E-TYP-09@2
(defenum E (A (List Int)) (B))
(count (pool E :capacity 2 :domain :cpu))
```

Zum Satz der Karte zu P8 gab das Dokument `(pool Float :capacity 8)` als gültigen Pool auf der GPU. Pools auf der GPU kennt das Modell nicht:

```fuga clean open=gpu-pools
(pool Float :capacity 8)
```

`Id` und die Texel-Typen kennt das Modell nicht (Kasten `library` in [[20-expressions]], Kasten `gpu-pools` in [[64-collections]]).
