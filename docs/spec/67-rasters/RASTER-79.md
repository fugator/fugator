---
type: rule
id: RASTER-79
title: "Die Typen der Raster"
status: decided
decisions:
  - "[[ADR-0111]]"
implementation: "`RASTERS` und `shape` in [[54-types]]; die drei Köpfe eines Typs liest `type_read` dort."
---
# RASTER-79 Die Typen der Raster

> `(Texture T)`, `(Volume T)` und `(GpuValue T)` sind die Typen der Raster mit zwei, drei und null Dimensionen und dem Texel-Typ `T`.

Satz N9 zu Punkt W1 ([[ADR-0111]], ohne Karte). Sie dürfen überall stehen, wo ein Typ steht: an einem Parameter, am Ergebnis, im Feld eines Records, in einer Liste.

```fuga clean value=2x1[1.25;1.75] size=2x1
(defop heller [(b (Texture Float))] -> (Texture Float) (+ b 1.0))
(heller (generate (rel 1.0) (fn [p] p.uv.x)))
```

```fuga clean value=2x1x1[1.25;1.75]
(defop heller [(b (Volume Float))] -> (Volume Float) (+ b 1.0))
(heller (generate (vox 2 1 1) (fn [p] p.uvw.x)))
```

```fuga clean value=gpu[1.5] size=2x1
(defop heller [(b (Texture Float)) (k (GpuValue Float))] -> (GpuValue Float) (+ k 1.0))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (heller a (mean a :else 0.0)))
```

```fuga clean value=2x1[1.25;1.75] size=2x1
(defrecord F (r (Texture Float)) (alt (List (Texture Float))))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      f (F :r a :alt [a a])]
  (+ f.r 1.0))
```

Ein Raster ist kein Wert mit dem Typ seiner Texel, und eines mit drei Dimensionen keines mit zweien:

```fuga finding=E-TYP-09@1 size=2x1
(defop f [] -> Float (generate (rel 1.0) (fn [p] 1.0)))
(f)
```

```fuga finding=E-TYP-09@2
(defop heller [(b (Texture Float))] -> (Texture Float) (+ b 1.0))
(heller (generate (vox 2 1 1) (fn [p] 1.0)))
```

```fuga finding=E-TYP-09@3 size=2x1
(defrecord Bild (r Float))
(let [a (generate (rel 1.0) (fn [p] 1.0))
      b (Bild :r a)]
  b.r)
```

Auch ein Raster in einer Liste oder in einem Fall hat den Typ nicht, den das Feld verlangt, und `with` prüft wie der Konstruktor:

```fuga finding=E-TYP-09@2 size=2x1
(defrecord Bild (rs (List Float)))
(let [b (Bild :rs [(generate (rel 1.0) (fn [p] 1.0))])]
  (count b.rs))
```

```fuga finding=E-TYP-09@2 size=2x1
(defrecord Bild (o (Option Float)))
(let [b (Bild :o (Some (generate (rel 1.0) (fn [p] 1.0))))]
  (match b.o ((Some r) 1) ((None) 0)))
```

```fuga finding=E-TYP-09@2 size=2x1
(defrecord Bild (r Float))
(let [b (with (Bild :r 1.0) :r (generate (rel 1.0) (fn [p] 1.0)))]
  b.r)
```
