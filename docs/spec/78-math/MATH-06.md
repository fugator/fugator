---
type: rule
id: MATH-06
title: "Deterministisch"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Das Modell rechnet jeden Namen dieses Kapitels nur aus seinen Argumenten, ohne Tick, Kontext und Lauf; so hält es, was [[ZS-30]] von nativem Code verlangt, der sich als deterministisch ausweist, und was [[AN-01]] annimmt."
---
# MATH-06 Deterministisch

> Die Operatoren dieses Teils weisen sich als deterministisch aus.

Satz N52 zu P1 ([[ADR-0107]]). [[ZS-30]] nimmt nur nativen Code aus, „der sich nicht als deterministisch ausweist“; diese Operatoren fallen also unter die Zusage, und [[AN-01]] verlangt, dass sie halten, was sie angeben. Das Rauschen ist ein Wert nur seiner Argumente, wie `hash` ([[RAND-05]]): Dasselbe `p` gibt in jedem Tick und an jeder Stelle dasselbe.

```fuga clean value=true
(= (noise2 (vec2 0.4 0.8)) (noise2 (vec2 0.4 0.8)))
```

```fuga clean value=0.20775586366653442,0.20775586366653442,0.20775586366653442
(let [n (+ (prev n 0) 1)]
  (fbm (vec2 0.3 0.7)))
```
