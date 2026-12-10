---
type: rule
id: IFACE-05
title: "Die zweite Instanz ist ein Fehler"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt weder Interfaces noch Instanzen (Kasten `interfaces` in [[59-interfaces]])"
---
# IFACE-05 Die zweite Instanz ist ein Fehler

> Steht `(instance Lerp Float …)` zweimal im Programm, oder `(derive Lerp Look)` neben `(instance Lerp Look …)`, ist die zweite ein Fehler; mit F3 A auch `(derive Eq Modus)` für ein Enum, das `=` schon hat.

Aus P2 ([[ADR-0036]]), unter der Überschrift "Eine Instanz je Interface und Typ." Die andere Antwort, dass die spätere Instanz gilt, hat Johannes nicht gewählt. v0.2 sagte ebenso: "genau eine Instanz pro Interface und Typ im Projekt". "F3 A" ist die Antwort auf F3, nach der ein Enum `=` von selbst hat ([[IFACE-01]]). Zwei Instanzen von `Groesse` für `Float`; die zweite ist ein Fehler:

```fuga clean open=library
(definterface Groesse [t]
  (groesse [(x t)] -> Float))
(instance Groesse Float
  (groesse [x] x))
(instance Groesse Float
  (groesse [x] (* x 2.0)))
```

`derive` neben einer Instanz für denselben Typ ist ebenso ein Fehler:

```fuga clean open=library
(defrecord Look (hell Float))
(derive Lerp Look)
(instance Lerp Look
  (lerp [a b w] b))
```

Ein Enum hat `=` von selbst, und `(derive Eq Modus)` wäre eine zweite Instanz; das ist ein Fehler:

```fuga clean open=library
(defenum Modus (Ruhe) (Wild))
(derive Eq Modus)
```

Für zwei verschiedene Typen gibt es je eine Instanz, und das ist gültig:

```fuga clean open=library
(definterface Groesse [t]
  (groesse [(x t)] -> Float))
(instance Groesse Float
  (groesse [x] x))
(instance Groesse Int
  (groesse [x] 1.0))
```

Für einen Record ohne `=` ist `(derive Eq Dot)` die erste Instanz und gültig:

```fuga clean open=library
(defrecord Dot (id Int))
(derive Eq Dot)
```
