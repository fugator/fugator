---
type: rule
id: TYPE-09
title: "Unbekannte Typen"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt weder Records noch Enums und hält an einem Typ in der Signatur eines `defop` an, den es nicht kennt (`signatures`)"
---
# TYPE-09 Unbekannte Typen

> Ein unbekannter Typ ist ein Fehler, ebenso ein kleingeschriebener in `defrecord` und `defenum` (P3).

Bestätigt als Z10 ([[ADR-0036]]). Den zweiten Satz von P3 trägt diese Regel mit: "Ebenso ein kleingeschriebener Typ in einem Feld, etwa `(defrecord Box (v t))`: Dort gibt es keine Typvariable `t` (Z10)." Ein Tippfehler im Typ ist ein Fehler:

```fuga clean open=signatures
(defop halb [(x Flaot)] -> Float
  (/ x 2.0))
(halb 1.0)
```

In `defrecord` und `defenum` gibt es keine Typvariable ([[TYPE-10]]); ein kleingeschriebener Typ ist dort ein Fehler:

```fuga clean open=library
(defrecord Box (v t))
```

```fuga clean open=library
(defenum Kiste (Voll (v t)) (Leer))
```

Mit einem Typ, den es gibt, ist dasselbe gültig:

```fuga clean open=library
(defrecord Box (v Float))
```
