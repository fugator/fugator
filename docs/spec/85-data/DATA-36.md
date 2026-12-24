---
type: rule
id: DATA-36
title: "Suchen ohne `=`"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-TYP-12
implementation: "`where_holds` in [[59-interfaces]], das die Signaturen in [[DATA-34]] und [[DATA-35]] fragen"
---
# DATA-36 Suchen ohne `=`

> Hat der Typ der Elemente kein `=`, sind `contains?` und `distinct` `E-TYP-12`.

Satz N86 zu P20 ([[ADR-0112]]).

```fuga finding=E-TYP-12@2
(defrecord K (n Int))
(contains? [(K :n 1)] (K :n 1))
```

```fuga finding=E-TYP-12@2
(defrecord K (n Int))
(count (distinct [(K :n 1)]))
```

```fuga clean value=true
(defrecord K (n Int))
(derive Eq K)
(contains? [(K :n 1)] (K :n 1))
```

Für einen Typ, den erst der Aufruf festlegt, sagt `:where`, dass er `Eq` braucht ([[IFACE-15]]):

```fuga finding=E-TYP-13@1
(defop drin [(xs (List t)) (x t)] -> Bool (contains? xs x))
(drin [1 2] 2)
```

```fuga clean value=true
(defop drin [(xs (List t)) (x t)] -> Bool :where [(Eq t)] (contains? xs x))
(drin [1 2] 2)
```
