---
type: rule
id: IFACE-05
title: "Die zweite Instanz ist ein Fehler"
status: proposed
diagnostic: E-TYP-14
decisions:
  - "[[ADR-0036]]"
---
# IFACE-05 Die zweite Instanz ist ein Fehler

> Steht `(instance Lerp Float …)` zweimal im Programm, oder `(derive Lerp Look)` neben `(instance Lerp Look …)`, ist die zweite ein Fehler; mit F3 A auch `(derive Eq Modus)` für ein Enum, das `=` schon hat.

Aus P2 ([[ADR-0036]]), unter der Überschrift "Eine Instanz je Interface und Typ." Die andere Antwort, dass die spätere Instanz gilt, hat Johannes nicht gewählt. v0.2 sagte ebenso: "genau eine Instanz pro Interface und Typ im Projekt". "F3 A" ist die Antwort auf F3, nach der ein Enum `=` von selbst hat ([[IFACE-01]]). Der Code ist `E-TYP-14` ([[ADR-0063]]). Zwei Instanzen von `Groesse` für `Float`; die zweite ist ein Fehler:

```fuga finding=E-TYP-14@3
(definterface Groesse [t] (groesse [(x t)] -> Float))
(instance Groesse Float (groesse [x] x))
(instance Groesse Float (groesse [x] (* x 2.0)))
```

`derive` neben einer Instanz für denselben Typ ist ebenso ein Fehler. `Lerp` gehört aber der Bibliothek, und was `derive` für `Lerp` schreibt, sagt sie ([[IFACE-07]]); dort hält das Modell an:

```fuga clean open=library
(defrecord Look (hell Float))
(derive Lerp Look)
(instance Lerp Look
  (lerp [a b w] b))
```

Ein Enum hat `=` von selbst, und `(derive Eq Modus)` wäre eine zweite Instanz; das ist ein Fehler:

```fuga finding=E-TYP-14@2
(defenum Modus (Ruhe) (Wild))
(derive Eq Modus)
```

Ebenso ein zweites `(derive Eq Dot)` und `derive Eq` für einen Typ, der `=` von selbst hat:

```fuga finding=E-TYP-14@3
(defrecord Dot (id Int))
(derive Eq Dot)
(derive Eq Dot)
```

```fuga finding=E-TYP-14@1
(derive Eq Float)
```

Für zwei verschiedene Typen gibt es je eine Instanz, und das ist gültig:

```fuga clean value=1.0
(definterface Groesse [t] (groesse [(x t)] -> Float))
(instance Groesse Float (groesse [x] x))
(instance Groesse Int (groesse [x] 1.0))
(groesse 3)
```

Für einen Record ohne `=` ist `(derive Eq Dot)` die erste Instanz und gültig:

```fuga clean value=true
(defrecord Dot (id Int))
(derive Eq Dot)
(= (Dot :id 1) (Dot :id 1))
```

## Modell

Der Prüfer der Typen findet die zweite Instanz in `declare_instances` und das zweite `derive` in `declare_derives` ([[59-interfaces]]).

```python
@rule('IFACE-05')
def second_instance(facts):
    return typed_findings(facts, 'E-TYP-14')
```
