---
type: rule
id: TYPE-08
title: "Kleingeschrieben ist eine Typvariable"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "im Prüfer der Typen ([[54-types]]): Ein kleingeschriebener Name an der Stelle eines Typs in der Signatur eines `defop` oder einer Methode ist eine Typvariable, ein großgeschriebener, den das Programm nicht kennt, ein Typ der Bibliothek, an dem das Modell anhält"
---
# TYPE-08 Kleingeschrieben ist eine Typvariable

> Ein kleingeschriebener Name an der Stelle eines Typs ist in der Signatur eines `defop` oder Interfaces eine Typvariable, ein großgeschriebener ein Typ.

Bestätigt als Z10 ([[ADR-0036]]); kern 2 Nr. 6 schreibt `(definterface Lerp [t] …)`. In `gleich` ist `t` eine Typvariable, und `(gleich 2.0)` ergibt 2.0:

```fuga clean value=2.0
(defop gleich [(x t)] -> t
  x)
(gleich 2.0)
```

In einem Interface ebenso: `t` ist seine Typvariable, `Float` ein Typ. Ein Programm, das nur ein Interface definiert, ist gültig:

```fuga clean
(definterface Mischen [t]
  (mischen [(a t) (b t) (w Float)] -> t))
```

Großgeschrieben ist `T` ein Typ. Kennt das Programm keinen Typ `T`, ist das ein Fehler ([[TYPE-09]]). Das Modell kennt nicht jeden Typ der Bibliothek und hält an `T` an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(defop gleich [(x T)] -> T
  x)
(gleich 2.0)
```
