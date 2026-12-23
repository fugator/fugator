---
type: rule
id: GPU-69
title: "Eine Zahl mit Punkt ist eine Zahl im Text"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`literal` in [[GPU-43]], ebenso in [[GPU-46]]"
---
# GPU-69 Eine Zahl mit Punkt ist eine Zahl im Text

> Auch eine Zahl mit Punkt ist eine Zahl im Text nach [[GPU-43]] und ein Literal nach [[GPU-46]]; dass sie kein `Int` ist, meldet allein `E-TYP-09`.

Satz S8 zu P8 ([[ADR-0109]]). `:max` ist ein `Int` ([[GPU-44]]), aber eine Grenze steht da, und „eine Schleife braucht eine Zahl im Text als Grenze“ wäre die falsche Hilfe:

```fuga finding=E-TYP-09@2 size=2x1
(let [n 2]
  (generate (rel 1.0) (fn [p] (iterate p.uv.x n (fn [x i] (* x 0.5)) :max 4.5))))
```

Über Raster ebenso ([[GPU-46]]):

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (iterate a 2.0 (fn [x i] x)))
```

Mit einem Namen fehlt die Zahl wirklich:

```fuga finding=E-SCHLEIFE-02@2 size=2x1
(let [n 2 m 4]
  (generate (rel 1.0) (fn [p] (iterate p.uv.x n (fn [x i] (* x 0.5)) :max m))))
```
