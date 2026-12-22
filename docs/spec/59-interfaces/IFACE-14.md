---
type: rule
id: IFACE-14
title: "`(derive Eq T)` vergleicht Feld für Feld"
status: decided
diagnostic: E-TYP-12
decisions:
  - "[[ADR-0063]]"
implementation: "`declare_derives` in [[59-interfaces]]; den Befund gibt [[IFACE-01]]"
---
# IFACE-14 `(derive Eq T)` vergleicht Feld für Feld

> `(derive Eq T)` gibt `T` ein `=`, das Feld für Feld vergleicht; hat ein Feld kein `=`, ist das `derive` `E-TYP-12`.

Z2 ([[ADR-0063]]), aus K5 („feldweise“) und [[IFACE-01]]. Ohne `(derive Eq Dot)` hat das Feld `a` kein `=`, und der Fehler steht am `derive`:

```fuga finding=E-TYP-12@3
(defrecord Dot (id Int) (x Float))
(defrecord Paar (a Dot))
(derive Eq Paar)
```

Mit `(derive Eq Dot)` davor vergleicht `=` Feld für Feld, und der Wert ist `true`:

```fuga clean value=true
(defrecord Dot (id Int) (x Float))
(defrecord Paar (a Dot))
(derive Eq Dot)
(derive Eq Paar)
(= (Paar :a (Dot :id 1 :x 0.5)) (Paar :a (Dot :id 1 :x 0.5)))
```

Die Reihenfolge der `derive` zählt nicht; ein Feld, das verschieden ist, macht die Records verschieden, und der Wert ist `false`:

```fuga clean value=false
(defrecord Dot (id Int) (x Float))
(defrecord Paar (a Dot))
(derive Eq Paar)
(derive Eq Dot)
(= (Paar :a (Dot :id 1 :x 0.5)) (Paar :a (Dot :id 2 :x 0.5)))
```

Ein Feld aus einer Liste hat `=` wie sie ([[DATA-38]]):

```fuga clean value=false
(defrecord Spur (punkte (List Float)))
(derive Eq Spur)
(= (Spur :punkte [1.0 2.0]) (Spur :punkte [1.0]))
```

An einem Feld, dessen `=` nur die Bibliothek kennt, wie einer Kurve ([[IFACE-12]]), hält das Modell an, und an einem Enum mit einem solchen Payload auch:

```fuga clean open=library
(defrecord Spur (punkte (Curve Vec2)))
(derive Eq Spur)
```

```fuga clean open=library
(defenum Spur (Bei (Curve Vec2)) (Nirgends))
(derive Eq Spur)
```
