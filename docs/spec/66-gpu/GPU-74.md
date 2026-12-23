---
type: rule
id: GPU-74
title: "Ein Raster entsteht nicht im GPU-Körper"
status: decided
diagnostic: E-GPU-04
decisions:
  - "[[ADR-0111]]"
---
# GPU-74 Ein Raster entsteht nicht im GPU-Körper

> `generate`, `fill` und jede geliftete Rechnung über eine Textur oder ein Volumen legen ein Raster an und sind in einem GPU-Körper `E-GPU-04`.

Satz N8 zu Punkt W5 ([[ADR-0111]], ohne Karte): Im GPU-Körper gilt [[GPU-29]], und [[GPU-68]] behält seinen Platz auf oberster Ebene. Auf einer GPU hieße das Raster ein ganzes Bild je Texel.

```fuga finding=E-GPU-04@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (mean (* a 2.0) :else 0.0))))
```

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (mean (generate (rel 1.0) (fn [q] q.uv.x)) :else 0.0)))
```

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (mean (fill (rel 1.0) 0.5) :else 0.0)))
```

Auch geliftete Namen der Bibliothek, eigene Operatoren und Methoden legen eines an:

```fuga finding=E-GPU-04@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (mean (max a 0.5) :else 0.0))))
```

```fuga finding=E-GPU-04@3 size=2x1
(defop halb [(x Float)] -> Float (* x 0.5))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (mean (halb a) :else 0.0))))
```

Der Weg ist, das Raster davor zu rechnen oder die Texel einzeln zu lesen:

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      m (mean (* a 2.0) :else 0.0)]
  (generate (rel 1.0) (fn [p] m)))
```

```fuga clean value=2x1[0.5;1.5] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (* 2.0 (texel a p.px)))))
```

Eine geliftete Rechnung nur über Werte auf der GPU mit null Dimensionen legt kein Bild an, und ein Aggregat über ein fertiges Bild auch nicht:

```fuga clean value=2x1[0.75;1.25] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (+ (texel a p.px) (mean a :else 0.0)))))
```

Das Feld eines Rasters aus Records und die Komponente eines Rasters aus Vektoren sind kein neues Raster, sondern ein Blick in das alte ([[RASTER-08]], [[RASTER-81]]):

```fuga clean value=2x1[0.5;0.5] size=2x1
(let [t (generate (rel 1.0) (fn [p] p.uv))]
  (generate (rel 1.0) (fn [p] (mean t.x :else 0.0))))
```

Entsteht das Raster in einem Operator, den ein GPU-Körper ruft, steht der Fehler am Aufruf, denn auf oberster Ebene geht derselbe Operator:

```fuga finding=E-GPU-04@2 size=2x1
(defop weiss [] -> Float (mean (fill (vox 2 1 1) 1.0) :else 0.0))
(generate (rel 1.0) (fn [p] (weiss)))
```

```fuga clean value=gpu[1.0]
(defop weiss [] -> (GpuValue Float) (mean (fill (vox 2 1 1) 1.0) :else 0.0))
(weiss)
```

## Modell

```python
@rule('GPU-74')
def raster_on_the_gpu(facts):
    bodies = gpu_bodies(facts)
    made = calls_of(facts, lambda head: head in ('generate', 'fill')) + [node for node, items in typing(facts).lifts if shows_raster(node, facts)]
    for line in sorted({line for node in made for line in reported(node, bodies)}):
        yield Finding('E-GPU-04', line, 'in einem GPU-Körper entsteht kein Raster; rechne es davor oder lies die Texel mit texel')
```
