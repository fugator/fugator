---
type: rule
id: TYPE-11
title: "Selbstbezug nur in einer Liste"
status: proposed
decisions:
  - "[[ADR-0036]]"
diagnostic: E-TYP-15
---
# TYPE-11 Selbstbezug nur in einer Liste

> Ein Typ enthält sich selbst nur in einer Liste.

Aus P4 ([[ADR-0036]]). Der Befund N31.1 sagt zu `31-daten`: "rekursiver Typ. Geht nur ueber eine Liste (kids), nie direkt als Feld." Gültig:

```fuga clean
(defenum Tree (Leaf) (Branch (len Float) (turn Float) (kids (List Tree))))
```

Ein Fehler, denn `Expr` enthält sich direkt:

```fuga finding=E-TYP-15@1
(defenum Expr (Num (v Float)) (Add (a Expr) (b Expr)))
```

Ebenso ein Record, der sich direkt enthält:

```fuga finding=E-TYP-15@1
(defrecord Kette (wert Float) (weiter Kette))
```

## Modell

Welche Typen sich enthalten, sieht der Prüfer an den Definitionen der Records und Enums ([[56-records]], `contains_itself`); die Regel gibt den Befund.

```python
@rule('TYPE-11')
def contains_itself(facts):
    return typed_findings(facts, 'E-TYP-15')
```
