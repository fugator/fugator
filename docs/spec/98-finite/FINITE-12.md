---
type: rule
id: FINITE-12
title: "Eine Zahl, die noch nie endlich war"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-12 Eine Zahl, die noch nie endlich war

> Ist der Wert einer Zelle eine einzelne Zahl, ein Vektor oder eine Farbe und war er seit dem Anfang oder dem letzten Reset noch nie endlich, ist es für die Zelle immer noch das erste Mal.

Satz N3 zu W2 ([[ADR-0162]]), wie bei einem Ausdruck, der scheitert ([[FAIL-12]]). Jedes `prev` liest dann seinen eigenen Startwert ([[PREV-04]]):

```fuga finding=W-HINWEIS-02@3 value=[1.0|2.0],[1.0|2.0],[1.0|2.0],[5.0|5.0]
(let [t (+ (prev t 0) 1)
      x (if (< t 3) (/ 0.0 0.0) 5.0)]
  [(prev x 1.0) (prev x 2.0)])
```

Der Körper eines `every-when` läuft dann noch einmal, wie nach einem ersten Lauf, der scheitert ([[FAIL-13]]):

```fuga clean value=inf,2.0,3.0,3.0,5.0,5.0
(let [t (+ (prev t 0) 1)
      x (if (= t 1) (/ 1.0 0.0) (float t))]
  (every-when (= 1 (mod t 2)) x))
```

Ein Reset leert die Zelle, und ein NaN füllt sie nicht ([[FAIL-11]]); hier löst er in Tick 4 aus:

```fuga clean value=9.0,1.0,5.0,9.0,9.0,1.0
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4)
    (let [x (if (= t 4) (/ 0.0 0.0) (if (= t 2) 5.0 1.0))]
      (prev x 9.0))))
```

## Modell

```python
GUARD['nothing'] = lambda held: held is None or isinstance(held, Unheld)
```
