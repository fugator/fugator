---
type: rule
id: TYPE-08
title: "Kleingeschrieben ist eine Typvariable"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt keine Interfaces und hält an einem Typ in der Signatur eines `defop` an, den es nicht kennt (`signatures`)"
---
# TYPE-08 Kleingeschrieben ist eine Typvariable

> Ein kleingeschriebener Name an der Stelle eines Typs ist in der Signatur eines `defop` oder Interfaces eine Typvariable, ein großgeschriebener ein Typ.

Bestätigt als Z10 ([[ADR-0036]]); kern 2 Nr. 6 schreibt `(definterface Lerp [t] …)`. In `gleich` ist `t` eine Typvariable, und `(gleich 2.0)` ergibt 2.0:

```fuga clean open=signatures
(defop gleich [(x t)] -> t
  x)
(gleich 2.0)
```

In einem Interface ebenso: `t` ist seine Typvariable, `Float` ein Typ.

```fuga clean open=library
(definterface Mischen [t]
  (mischen [(a t) (b t) (w Float)] -> t))
```

Großgeschrieben ist `T` ein Typ. Kennt das Programm keinen Typ `T`, ist das ein Fehler ([[TYPE-09]]):

```fuga clean open=signatures
(defop gleich [(x T)] -> T
  x)
(gleich 2.0)
```
