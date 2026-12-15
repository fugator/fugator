---
type: rule
id: COLL-01
title: "Die Operatoren über Sammlungen gehören zur Bibliothek"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "die Typen der Operationen in [[64-collections]] (`take` und `type_operation`); den Befund `E-AUFRUF-01` meldet [[DEFOP-34]]"
---
# COLL-01 Die Operatoren über Sammlungen gehören zur Bibliothek

> Die eingebauten Operatoren über Sammlungen gehören zur Bibliothek und nehmen die Arten, die kern 5 und E11 ihnen nennen.

N24 ([[ADR-0052]], P11). Welche Arten das sind, zeigt die Tabelle unter P11 im Dokument des Pakets. `count` nimmt eine Liste, eine `Seq` oder einen Pool; über einen Pool zählt es die belegten Plätze ([[COLL-18]]). Hier ist der Pool an den Plätzen 0 und 2 belegt:

```fuga clean value=3
(count [7 7 7])
```

```fuga clean value=4
(count (range 4))
```

```fuga clean value=2
(count (filter (pool Int :capacity 4 :domain :cpu :init (fn [i] i))
               (fn [p] (= (mod p 2) 0))))
```

Ein Name hat eine Signatur (K1 Regel 4); dass ein Name über mehrere Arten geht, ist hier die Ausnahme, die P11 nennt. Wie viele Argumente ein Operator nimmt und welche Angaben, steht in der Tabelle `OPERATIONS` in [[64-collections]], welche Typen, in `type_operation` dort. Weicht ein Aufruf in der Zahl der Argumente oder in den Angaben davon ab, ist das `E-AUFRUF-01` ([[DEFOP-34]]). Mit zwei Zahlen nennt kern 5 `range` nicht:

```fuga finding=E-AUFRUF-01@1
(range 0 6)
```

Ebenso an einer Angabe, die der Operator nicht nimmt; so schreibt `26-schwarm` noch `:empty` an `mean` (Z13):

```fuga finding=E-AUFRUF-01@1
(count [1 2] :empty 0)
```

Und an einer Angabe ohne Wert oder zweimal:

```fuga finding=E-AUFRUF-01@1
(iterate 1 3 (fn [s i] (* s 2)) :max)
```
