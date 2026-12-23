---
type: rule
id: RASTER-87
title: "Eine Typvariable allein steht für das ganze Raster"
status: decided
decisions:
  - "[[ADR-0111]]"
implementation: "`only_beside_texels` und `lifted_call` in [[54-types]]; an der Signatur entscheidet [[RASTER-31]]."
---
# RASTER-87 Eine Typvariable allein steht für das ganze Raster

> Ein Operator, bei dem ein Parameter nur eine Typvariable als Typ hat, wird nicht geliftet; bekommt er ein Raster, steht sie für das ganze Raster.

Satz N22 zu Punkt P3 ([[ADR-0111]], ohne Karte). Allein steht eine Typvariable „für jeden Typ, auch für eine Liste“ ([[TYPE-16]]), also auch für ein ganzes Raster; ein solcher Operator nimmt nicht nur Texel-Typen und wird nach [[RASTER-31]] nicht geliftet. Was er tut, sieht man, wo er zählt statt rechnet:

```fuga clean value=2 size=2x1
(defop paar [(x t) (y t)] -> Int (count [x y]))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (paar a a))
```

```fuga clean value=2x1[0.25;0.75] size=2x1
(defop halbweg [(x t) (y t)] -> t :where [(Lerp t)] (lerp x y 0.5))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (halbweg a a))
```

`t` ist im zweiten Programm `(Texture Float)`, und dafür genügt die Instanz von `Float` ([[FADE-52]]). Steht `t` für ein Raster, passt kein Wert der CPU daneben:

```fuga finding=E-TYP-09@3 size=2x1
(defop paar [(x t) (y t)] -> Int (count [x y]))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (paar a 1.0))
```

Ein Parameter allein genügt dafür, auch neben einem, der ein `Float` ist:

```fuga finding=E-TYP-09@3 size=2x1
(defop erst [(x Float) (y t)] -> Float x)
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (erst a a))
```

```fuga clean value=1.0 size=2x1
(defop erst [(x Float) (y t)] -> Float x)
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (erst 1.0 a))
```
