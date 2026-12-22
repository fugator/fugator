---
type: rule
id: TYPE-11
title: "Selbstbezug nur in einer Liste"
status: decided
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

Ein anderer Typ der Bibliothek ist keine Liste, auch wenn er enden kann wie `Option`; ebenso im Kreis über einen zweiten Record:

```fuga finding=E-TYP-15@1
(defrecord Knoten (wert Int) (links (Option Knoten)))
1
```

```fuga finding=E-TYP-15@1,E-TYP-15@2
(defrecord Halter (teil (Option Teil)))
(defrecord Teil (halter Halter))
1
```

Steht auf dem Weg eine Liste, ist es gültig, innen wie außen:

```fuga clean value=1
(defrecord Baum (kinder (Option (List Baum))) (nachbarn (List (Option Baum))))
1
```

Ein Feld vom Typ einer Funktion enthält keinen Wert der Typen, die sie nimmt und gibt ([[REC-03]]):

```fuga clean value=1
(defrecord Regel (weiter (Fn [Int] Regel)))
1
```

## Modell

Welche Typen sich enthalten, sieht der Prüfer an den Definitionen der Records und Enums ([[56-records]], `contains_itself`); die Regel gibt den Befund.

```python
@rule('TYPE-11')
def contains_itself(facts):
    return typed_findings(facts, 'E-TYP-15')
```
