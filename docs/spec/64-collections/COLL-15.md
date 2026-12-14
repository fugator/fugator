---
type: rule
id: COLL-15
title: "Ein Pool trägt Werte fester Größe"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`eval_pool` in [[COLL-14]] und `pool_of` in [[48-for-each]]: Das Modell kennt Pools aus `Int`, `Float` und `Bool`"
---
# COLL-15 Ein Pool trägt Werte fester Größe

> Ein Pool trägt Werte fester Größe: im GPU-Pool Texel-Typen und Records daraus, im CPU-Pool auch `Id`.

N21 ([[ADR-0052]], Karte zu P8). Ein `for-each` mit einer Zahl im Körper ergibt einen Pool von Zahlen mit derselben Belegung ([[COLL-16]]). Im Dokument stand ein Pool aus Records, an Platz 0 mit `age` 1.0 und an Platz 2 mit 2.5, und `(sum (for-each [p ps] p.age))` ergab 3.5. Records kennt das Modell nicht; mit Zahlen heißt es so:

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

Zum Satz der Karte zu P8 gab das Dokument `(pool Float :capacity 8)` als gültigen Pool auf der GPU ([[GPU-03]]):

```fuga clean value=gpu<_|_|_|_|_|_|_|_>
(pool Float :capacity 8)
```

Records und `Id` kennt das Modell nicht (Kasten `records` in [[56-records]]); ein Feld vom Typ `Id` im Element eines Pools auf der GPU ist `E-GPU-08` ([[GPU-33]]).
