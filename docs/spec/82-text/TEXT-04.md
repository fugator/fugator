---
type: rule
id: TEXT-04
title: "Deterministisch"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "Das Modell rechnet jeden Namen nur aus seinen Argumenten, ohne Tick, Kontext und Lauf; so hält es, was [[ZS-30]] verlangt und was [[AN-01]] annimmt."
---
# TEXT-04 Deterministisch

> Die Operatoren für Text und Daten weisen sich als deterministisch aus.

Satz N4 zu P1 ([[ADR-0112]]). [[ZS-30]] nimmt nur nativen Code aus, „der sich nicht als deterministisch ausweist“; diese Operatoren fallen also unter die Zusage, und [[AN-01]] verlangt, dass sie halten, was sie angeben. Dasselbe Argument gibt in jedem Tick und an jeder Stelle dasselbe, auch die Folge der Einträge einer Map ([[DATA-14]]) und die Ziffern einer `Float` ([[TEXT-09]]).

```fuga clean value=true
(= (str (/ 1.0 3.0)) (str (/ 1.0 3.0)))
```

```fuga clean value=["rot"|"blau"],["rot"|"blau"],["rot"|"blau"]
(let [n (+ (prev n 0) 1)]
  (keys {"rot" 1 "blau" 2}))
```
