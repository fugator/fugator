---
type: rule
id: FINITE-09
title: "Ein Raster von Records"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "kein eigener Code: Ein Texel, der ein Record ist, hat seine Felder als Teile (`opened` in [[FINITE-06]])"
---
# FINITE-09 Ein Raster von Records

> In einem Raster von Records zählt jedes Feld eines Texels für sich, als wäre es ein eigenes Raster.

Satz N33 zu P5 ([[ADR-0162]]), aus [[RASTER-08]]: „Ein Raster von Records ist ein Record aus Rastern“. `a` wird in Tick 3 NaN und bleibt stehen, `b` zählt weiter:

```fuga clean value=[1x1[1.0]|1x1[1.0]],[1x1[2.0]|1x1[2.0]],[1x1[2.0]|1x1[3.0]],[1x1[4.0]|1x1[4.0]] size=1x1
(defrecord Feld (a Float) (b Float))
(let [t (+ (prev t 0) 1)
      f (float t)
      r (generate (rel 1.0) (fn [p] (Feld :a (if (= t 3) (/ 0.0 0.0) f) :b f)))
      d (prev r (generate (rel 1.0) (fn [p] (Feld :a 0.0 :b 0.0))))]
  [r.a r.b])
```
