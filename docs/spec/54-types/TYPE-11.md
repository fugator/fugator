---
type: rule
id: TYPE-11
title: "Selbstbezug nur in einer Liste"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt weder Records noch Enums"
---
# TYPE-11 Selbstbezug nur in einer Liste

> Ein Typ enthält sich selbst nur in einer Liste.

Aus P4 ([[ADR-0036]]). Der Befund N31.1 sagt zu `31-daten`: "rekursiver Typ. Geht nur ueber eine Liste (kids), nie direkt als Feld." Gültig:

```fuga clean open=library
(defenum Tree (Leaf) (Branch (len Float) (turn Float) (kids (List Tree))))
```

Ein Fehler, denn `Expr` enthält sich direkt:

```fuga clean open=library
(defenum Expr (Num (v Float)) (Add (a Expr) (b Expr)))
```

Ebenso ein Record, der sich direkt enthält:

```fuga clean open=library
(defrecord Kette (wert Float) (weiter Kette))
```
