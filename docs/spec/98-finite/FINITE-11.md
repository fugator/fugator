---
type: rule
id: FINITE-11
title: "Der alte Wert eines Teils"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-11 Der alte Wert eines Teils

> Der alte Wert eines Teils ist der an derselben Stelle: dasselbe Feld, derselbe Platz einer Liste, derselbe Schlüssel einer Map, derselbe Platz eines Pools mit derselben Generation, derselbe Fall eines Enums, der Texel, den ein `prev` dort läse.

Satz N35 zu P5 ([[ADR-0162]]). In einer Liste gehört ein Element zu seinem Platz, nicht zu sich selbst. In Tick 2 fällt das erste von zweien weg, und das zweite wird zugleich NaN: Es steht jetzt auf Platz 0 und bekommt dort den alten Wert des ersten. Wer das nicht will, nimmt einen Pool, in dem jedes seinen Platz behält, oder schreibt `(finite neu alt)` ([[FINITE-03]]):

```fuga clean value=[12.0|22.0],[12.0]
(let [t (+ (prev t 0) 1)
      xs (if (= t 1) [12.0 22.0] [(/ 0.0 0.0)])
      d (prev xs (list Float))]
  xs)
```

In einer Map zählt der Schlüssel, nicht die Folge:

```pycon
>>> text = '''(let [t (+ (prev t 0) 1)
...       m (if (= t 1) {"a" 1.0 "b" 2.0} {"b" (/ 0.0 0.0) "a" 5.0})
...       d (prev m {"a" 0.0})]
...   m)'''
>>> [show_value(m) for m, effects in run_ticks(read(text), 2, ())]
['{"a" 1.0 "b" 2.0}', '{"b" 2.0 "a" 5.0}']
```

Ein Fall eines Enums hat nur mit demselben Fall etwas gemein. Der alte ist hier `(Punkt)`, also gibt es keinen Radius, und es gilt [[FINITE-13]]:

```fuga clean value=7.0,0.0,7.0,7.0
(defenum Form (Punkt) (Kreis (r Float)))
(let [t (+ (prev t 0) 1)
      f (if (= t 1) (Punkt) (Kreis (/ 1.0 0.0)))]
  (match (prev f (Kreis 7.0)) ((Kreis r) r) ((Punkt) 0.0)))
```

Auch wo eine Stelle zwischendurch weg war, hat sie danach keinen alten Wert mehr:

```fuga clean value=[8.0|9.0],[1.0|2.0],[1.0],[1.0|9.0]
(let [t (+ (prev t 0) 1)
      xs (if (= t 1) [1.0 2.0] (if (= t 2) [1.0] [1.0 (/ 0.0 0.0)]))]
  (prev xs [8.0 9.0]))
```

Ein Raster, das zugleich größer wird, liest seinen alten Texel, wie ein `prev` ihn dort läse, aus dem Raster in der neuen Größe ([[RASTER-58]]). In Tick 1 sind es zwei Texel, 10.0 und 11.0, in Tick 2 vier, und die ersten beiden sind NaN:

```fuga clean value=2x1[10.0;11.0],4x1[10.0;10.25;22.0;23.0] size=4x1
(let [t (+ (prev t 0) 1)
      ganz 1.0
      k (prev ganz 0.5)
      s (generate (rel k) (fn [p] (if (and (= t 2) (< p.px.x 2)) (/ 0.0 0.0) (+ (float p.px.x) (* 10.0 (float t))))))
      d (prev s (generate (rel k) (fn [p] 0.0)))]
  s)
```

Ein Texel, in den dabei einer eingeht, der nie endlich war, hat keinen alten Wert; hier sind es in Tick 3 die beiden linken, und sie kommen aus dem Startwert:

```fuga clean value=2x1[7.0;7.0],2x1[7.0;1.0],4x1[7.0;7.0;1.0;1.0] size=4x1
(let [t (+ (prev t 0) 1)
      ganz 1.0
      k (prev ganz 0.5)
      s (generate (rel k) (fn [p] (if (< p.px.x (if (= t 1) 1 2)) (/ 0.0 0.0) 1.0)))
      d (prev s (generate (rel k) (fn [p] 7.0)))]
  d)
```

So auch, wenn ein Swap die Größe ändert ([[SWAP-64]]). Der linke von zwei Texeln war nie endlich, und in drei von vieren geht er ein:

```fuga clean value=2x1[7.0;7.0],2x1[7.0;1.0],4x1[7.0;7.0;7.0;1.0] size=4x1
(let [s (generate (rel 0.5) (fn [p] (if (< p.px.x 1) (/ 0.0 0.0) 1.0)))
      d (prev s (generate (rel 0.5) (fn [p] 7.0)))]
  d)
;; === swap 2
(let [s (generate (rel 1.0) (fn [p] (if (< p.px.x 1) (/ 0.0 0.0) 1.0)))
      d (prev s (generate (rel 1.0) (fn [p] 7.0)))]
  d)
```

## Modell

```python
def nan_rest(held):
    """What a cell holds, with NaN for each part that was never finite: what is computed of it is not finite either."""
    return part_by_part(held, None, lambda part, _: by_parts(lambda c: math.nan, part.neutral) if isinstance(part, Unheld) else part)


def resized_held(old, size):
    """A raster in a cell at another size, as a prev reads it there (RASTER-58)."""
    return cell_takes(resized(nan_rest(old), size), None) if any(isinstance(part, Unheld) for part in singles(old)) else resized(old, size)


GUARD['resized'] = resized_held


def counterparts(old, new):
    """The parts of an old value by their places, for a new one: of a raster of another size what a prev reads there (RASTER-58)."""
    if isinstance(old, Raster) and old.size != new.size:
        old = cell_takes(resized(nan_rest(old), new.size), None)
    return dict(opened(old) or ())
```
