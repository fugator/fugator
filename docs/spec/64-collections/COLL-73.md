---
type: rule
id: COLL-73
title: "Was ein Pool auf der CPU trägt"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0111]]"
implementation: "`fixed_size` in [[54-types]]; der Prüfer der Typen gibt den Befund."
---
# COLL-73 Was ein Pool auf der CPU trägt

> Ein Pool auf der CPU trägt jeden Typ fester Größe: die Texel-Typen, `Id`, `StrokeId`, `Unit`, `Duration`, `ShowTime` und jedes Enum und jeden Record, dessen Teile alle solche Typen sind; jeder andere Typ ist dort `E-TYP-09`.

Satz N13 zu Punkt W4 ([[ADR-0111]], ohne Karte). [[COLL-15]] sagt zwei Dinge: „Ein Pool trägt Werte fester Größe“, und dann, was das heißt, „im CPU-Pool auch `Id`“. Auf der CPU gilt der erste Halbsatz; [[EFFECT-04]] lässt dort auch `Unit` zu, das der zweite nicht nennt.

```fuga clean value=0
(count (pool Duration :capacity 2 :domain :cpu))
```

```fuga clean value=0
(defrecord Teilchen (id Id) (seit ShowTime) (pos Vec2))
(count (pool Teilchen :capacity 4 :domain :cpu))
```

```fuga clean value=[0|0|0]
[(count (pool Id :capacity 2 :domain :cpu)) (count (pool StrokeId :capacity 2 :domain :cpu)) (count (pool Unit :capacity 2 :domain :cpu))]
```

Ein Enum darf dort Payloads haben, wenn alle ihre Teile solche Typen sind, also auch `Option`:

```fuga clean value=0
(defenum Wert (Zahl Float) (Leer))
(count (pool Wert :capacity 2 :domain :cpu))
```

```fuga clean value=0
(defrecord Ziel (wer (Option Id)))
(count (pool Ziel :capacity 2 :domain :cpu))
```

Ein `String`, eine Liste, ein Raster, eine Funktion und ein Typ, der sich selbst enthält, haben keine feste Größe:

```fuga finding=E-TYP-09@1
(count (pool String :capacity 2 :domain :cpu))
```

```fuga finding=E-TYP-09@2
(defrecord Name (text String))
(count (pool Name :capacity 2 :domain :cpu))
```

```fuga finding=E-TYP-09@2
(defenum Marke (Mit (List Int)) (Ohne))
(count (pool Marke :capacity 2 :domain :cpu))
```

```fuga finding=E-TYP-09@1
(count (pool (Option String) :capacity 2 :domain :cpu))
```

```fuga finding=E-TYP-09@1
(count (pool (Texture Float) :capacity 2 :domain :cpu))
```

Das gilt auch für ein `Option` in einem `Option`, und wo erst ein Aufruf den Typ festlegt:

```fuga finding=E-TYP-09@2
(defrecord R (a (Option (Option (List Int)))))
(count (pool R :capacity 2 :domain :cpu))
```

```fuga finding=E-TYP-09@1
(let [f (fn [a] (for-each [p (pool Int :capacity 1 :domain :cpu)] (Some (Some a))))]
  (f [1]))
```

```fuga clean value=0
(let [f (fn [a] (for-each [p (pool Int :capacity 1 :domain :cpu)] (Some (Some a))))]
  (count (f 1)))
```

Auf der GPU trägt ein Pool nur Texel-Typen ([[GPU-84]], [[RASTER-90]]):

```fuga finding=E-TYP-09@2
(defenum Wert (Zahl Float) (Leer))
(count (pool Wert :capacity 2))
```

Über einem Pool auf der CPU rechnet der Körper dort und liest kein Texel; ein `(GpuValue Float)` ist kein Wert fester Größe der CPU:

```fuga finding=E-TYP-09@3
(let [r (fill (pixels 2 1) 1.0)]
  (for-each [x (append (pool Float :capacity 2 :domain :cpu) [0.5])]
    (texel r (ivec2 0 0))))
```

Kann der Pool auf der CPU oder auf der GPU liegen, hält das Modell an (Kasten `pool-domains` in [[64-collections]]); ein Fehler ist nur, was auf keiner der beiden Seiten geht. `Some` trägt ein Pool der CPU, das Texel einer der GPU, ein `String` keiner:

```fuga clean open=pool-domains
(let [p (pool Int :capacity 2)
      q (pool Int :capacity 2 :domain :cpu)]
  (for-each [x (if (< 1 2) p q)] (Some x)))
```

```fuga clean open=pool-domains
(let [r (fill (pixels 2 1) 1.0)
      p (pool Int :capacity 2)
      q (pool Int :capacity 2 :domain :cpu)]
  (for-each [x (if (< 1 2) p q)] (texel r (ivec2 0 0))))
```

```fuga finding=E-TYP-09@3 open=pool-domains
(let [p (pool Int :capacity 2)
      q (pool Int :capacity 2 :domain :cpu)]
  (for-each [x (if (< 1 2) p q)] "a"))
```

## Modell

```python
POOLED_TYPES.extend([ID, UNIT_TYPE, *(Con(name) for name in ('StrokeId', 'Duration', 'ShowTime'))])
```
