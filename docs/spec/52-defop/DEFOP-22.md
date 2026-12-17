---
type: rule
id: DEFOP-22
title: "Positionelle Parameter"
status: decided
source: "K1 Regel 1, Satz 1"
decisions:
  - "[[ADR-0063]]"
implementation: "`param_parts` in [[52-defop]], der Befund in [[DEFOP-34]]"
---
# DEFOP-22 Positionelle Parameter

> Im Parametervektor sind Einträge ohne Keyword positionell und Pflicht, in dieser Reihenfolge.

Z1.14 ([[ADR-0063]]). Die Argumente gehen in der Reihenfolge der Parameter; der Wert ist 2.0:

```fuga clean value=2.0
(defop minus [(a Float) (b Float)] -> Float (- a b))
(minus 3.0 1.0)
```

Fehlt eines, ist es `E-AUFRUF-01` ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@2
(defop minus [(a Float) (b Float)] -> Float (- a b))
(minus 3.0)
```
