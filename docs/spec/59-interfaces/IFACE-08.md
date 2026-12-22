---
type: rule
id: IFACE-08
title: "Ein Enum, dessen Payload kein `=` hat"
status: decided
diagnostic: E-TYP-12
decisions:
  - "[[ADR-0063]]"
implementation: "`enum_equality` in [[56-records]]; den Befund gibt [[IFACE-01]]"
---
# IFACE-08 Ein Enum, dessen Payload kein `=` hat

> Hat ein Payload eines Enums kein `=`, hat das Enum kein `=`.

N2 zu F2 ([[ADR-0063]]): Johannes wählte am 14.12.2026 um 14:12:39 UTC „A: Das Enum hat dann kein =“; das beantwortet [[NR-44]]. Der Fehler steht dort, wo jemand vergleicht (`E-TYP-12`, [[IFACE-01]]). `Dot` hat hier kein `=`, also auch `Spur` nicht:

```fuga finding=E-TYP-12@3
(defrecord Dot (id Int))
(defenum Spur (Bei Dot) (Nirgends))
(= (Bei (Dot :id 1)) (Bei (Dot :id 1)))
```

`=` gehört zum Typ, nicht zum einzelnen Wert; auch zwei `(Nirgends)` lassen sich nicht vergleichen:

```fuga finding=E-TYP-12@3
(defrecord Dot (id Int))
(defenum Spur (Bei Dot) (Nirgends))
(= (Nirgends) (Nirgends))
```

Jeder Vergleich ist ein eigener Fehler, an seiner Stelle:

```fuga finding=E-TYP-12@3,E-TYP-12@4
(defrecord Dot (id Int))
(defenum Spur (Bei Dot) (Nirgends))
(let [a (= (Nirgends) (Nirgends))]
  (= (Bei (Dot :id 1)) (Bei (Dot :id 1))))
```

Wer nicht vergleicht, darf das Enum frei gebrauchen; der Wert ist 7:

```fuga clean value=7
(defrecord Dot (id Int))
(defenum Spur (Bei Dot) (Nirgends))
(match (Bei (Dot :id 7))
  ((Bei d) d.id)
  ((Nirgends) 0))
```

Mit `(derive Eq Dot)` hat jeder Payload `=` ([[IFACE-02]]), und der Wert ist `true`:

```fuga clean value=true
(defrecord Dot (id Int))
(derive Eq Dot)
(defenum Spur (Bei Dot) (Nirgends))
(= (Bei (Dot :id 1)) (Bei (Dot :id 1)))
```

Eine Liste hat `=`, wenn ihre Elemente es haben ([[DATA-38]]); ein Payload aus einer Liste ist so viel wert wie sein Element:

```fuga clean value=true
(defenum Spur (Bei (List Int)) (Nirgends))
(= (Nirgends) (Nirgends))
```

```fuga finding=E-TYP-12@3
(defrecord Dot (id Int))
(defenum Spur (Bei (List Dot)) (Nirgends))
(= (Nirgends) (Nirgends))
```

Was `=` an einer Kurve ist, kennt nur die Bibliothek ([[IFACE-12]]), und dort hält das Modell an:

```fuga clean open=library
(defenum Spur (Bei (Curve Vec2)) (Nirgends))
(= (Nirgends) (Nirgends))
```
