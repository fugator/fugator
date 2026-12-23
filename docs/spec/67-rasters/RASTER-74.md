---
type: rule
id: RASTER-74
title: "sample übergeht eine eigene Instanz von Lerp"
status: decided
decisions:
  - "[[ADR-0104]]"
implementation: "`by_parts` in [[67-rasters]]."
---
# RASTER-74 `sample` übergeht eine eigene Instanz von `Lerp`

> Ein `sample` mit Filter auf einem Raster aus Records, für deren Typ das Programm mit `instance`, nicht mit `derive`, eine Instanz von `Lerp` schreibt, filtert Feld für Feld wie jedes andere und übergeht die Instanz.

Satz S26 aus F10 ([[ADR-0104]], ohne Karte; beantwortet [[NR-83]]). [[RASTER-08]] rechnet jede Rechnung über einem Raster aus Records Feld für Feld, und `sample` filtert „komponentenweise“ ([[RASTER-47]]). Ein Farbton, der über 1 auf 0 zurückspringt; die eigene Instanz nähme den näheren Wert. Bei 2 × 1 liegt (0.5, 0.5) genau zwischen den beiden Texeln, und `sample` gibt nach dem Satz `gpu[(Ton :h 0.5 :s 1.0)]`, nicht `gpu[(Ton :h 0.1 :s 1.0)]`, wie die Instanz es rechnete. Den Hinweis gibt [[RASTER-75]]:

```fuga finding=W-HINWEIS-17@4 size=2x1
(defrecord Ton (h Float) (s Float))
(instance Lerp Ton (lerp [a b w] (if (< w 0.5) a b)))
(let [r (generate (rel 1.0) (fn [p] (Ton :h (if (< p.uv.x 0.5) 0.9 0.1) :s 1.0)))]
  (sample r (vec2 0.5 0.5)))
```

```fuga finding=W-HINWEIS-17@4 value=gpu[0.5] size=2x1
(defrecord Ton (h Float) (s Float))
(instance Lerp Ton (lerp [a b w] (if (< w 0.5) a b)))
(let [r (generate (rel 1.0) (fn [p] (Ton :h (if (< p.uv.x 0.5) 0.9 0.1) :s 1.0)))
      ton (sample r (vec2 0.5 0.5))]
  ton.h)
```

Ohne die Instanz rechnet es dasselbe:

```fuga clean value=gpu[0.5] size=2x1
(defrecord Ton (h Float) (s Float))
(let [r (generate (rel 1.0) (fn [p] (Ton :h (if (< p.uv.x 0.5) 0.9 0.1) :s 1.0)))
      ton (sample r (vec2 0.5 0.5))]
  ton.h)
```

Feld für Feld heißt bei einem Feld aus `Float`, was `sample` über einem Raster aus `Float` gibt:

```fuga clean value=gpu[0.5] size=2x1
(let [r (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) 0.9 0.1)))]
  (sample r (vec2 0.5 0.5)))
```
