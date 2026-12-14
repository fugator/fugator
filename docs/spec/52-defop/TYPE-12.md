---
type: rule
id: TYPE-12
title: "Keyword gleich Name"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "`param_parts` in [[52-defop]]: Heißt das Keyword nicht wie der Name, sind die Parameter nicht geschrieben, wie [[FORM-01]] verlangt"
---
# TYPE-12 Keyword gleich Name

> Keyword und Name sind gleich, `:wobble (w Float)` ist ein Fehler.

Aus P7 ([[ADR-0036]]), zu K1 Regel 1: "Ein Eintrag mit vorangestelltem Keyword ist benannt: `:wobble (wobble Float)`." Das Keyword eines benannten Parameters und sein Name sind dasselbe Wort. Der Satz steht hier, bei den Parametern eines `defop`, und behält seine Kennung (T5 in [[ADR-0063]]). Hier heißen sie verschieden; das ist eine falsche Schreibweise, `E-FORM-03` ([[FORM-01]]):

```fuga finding=E-FORM-03@1
(defop wackeln [(x Float) :wobble (w Float :default 0.0)] -> Float
  (+ x w))
(wackeln 1.0 :wobble 0.5)
```

So ist es gültig, und der Wert ist 1.5:

```fuga clean value=1.5
(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float
  (+ x wobble))
(wackeln 1.0 :wobble 0.5)
```
