---
type: rule
id: TYPE-12
title: "Keyword gleich Name"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell hält an jedem `defop` mit benannten Parametern an (Kasten `parameters` in [[52-defop]])"
---
# TYPE-12 Keyword gleich Name

> Keyword und Name sind gleich, `:wobble (w Float)` ist ein Fehler.

Aus P7 ([[ADR-0036]]), zu K1 Regel 1: "Ein Eintrag mit vorangestelltem Keyword ist benannt: `:wobble (wobble Float)`." Das Keyword eines benannten Parameters und sein Name sind dasselbe Wort. Hier heißen sie verschieden, und das ist ein Fehler:

```fuga clean open=parameters
(defop wackeln [(x Float) :wobble (w Float :default 0.0)] -> Float
  (+ x w))
(wackeln 1.0 :wobble 0.5)
```

So ist es gültig, und der Wert ist 1.5:

```fuga clean open=parameters
(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float
  (+ x wobble))
(wackeln 1.0 :wobble 0.5)
```
