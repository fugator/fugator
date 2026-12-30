---
type: rule
id: FINITE-06
title: "Was einzeln zählt"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-06 Was einzeln zählt

> Nicht angenommen wird die Zahl selbst oder, wenn sie Teil eines Vektors, einer Farbe oder eines Texels ist, dieser als Ganzes; Felder eines Records und Elemente einer Sammlung zählen einzeln.

Satz N30 zu P5 ([[ADR-0162]]), aus `ne-abschluss.md` 6.5 Punkt 3. Von einem Vektor wird nur die erste Zahl NaN, und er behält sich ganz:

```fuga clean value=[0.0|1.0],[0.0|2.0],[0.0|2.0],[0.0|3.0],[0.0|4.0]
(let [t (+ (prev t 0) 1)
      v (+ (prev v (vec2 0.0 0.0)) (vec2 (if (= t 3) (/ 0.0 0.0) 0.0) 1.0))]
  [v.x v.y])
```

An einem Record zählt jedes Feld für sich: `pos` bleibt in Tick 3 stehen, `alter` zählt weiter.

```fuga finding=W-HINWEIS-02@4 value=[1.0|1.0],[2.0|2.0],[2.0|3.0],[3.0|4.0],[4.0|5.0]
(defrecord Teil (pos Vec2) (alter Float))
(let [t (+ (prev t 0) 1)
      p (Teil :pos (+ (prev p.pos (vec2 0.0 0.0)) (vec2 (if (= t 3) (/ 0.0 0.0) 1.0) 0.0))
              :alter (+ (prev p.alter 0.0) 1.0))]
  [p.pos.x p.alter])
```

Ebenso jedes Element einer Liste; hier wird das erste in Tick 3 Unendlich:

```fuga clean value=[1.0|2.0],[2.0|4.0],[2.0|6.0],[3.0|8.0],[4.0|10.0]
(let [t (+ (prev t 0) 1)
      xs (for-each [x (prev xs [0.0 0.0]) :index i]
           (if (= i 0) (+ x (if (= t 3) (/ 1.0 0.0) 1.0)) (+ x 2.0)))]
  xs)
```

Zahlen in einer Liste in einem Record in einer Liste zählen jede für sich:

```fuga clean value=[[1.0|5.0]],[[1.0|6.0]]
(defrecord L (xs (List Float)))
(let [t (+ (prev t 0) 1)
      ls [(L :xs [(if (= t 1) 1.0 (/ 0.0 0.0)) (+ 4.0 (float t))])]
      d (prev ls [(L :xs [0.0 0.0])])]
  (for-each [l ls] l.xs))
```

Ebenso die beiden Hälften eines Paars, und was an den Plätzen eines Pools steht:

```fuga clean value="1.0/1.0","1.0/2.0","3.0/3.0"
(let [t (+ (prev t 0) 1)
      p (pair (if (= t 2) (/ 0.0 0.0) (float t)) (float t))
      d (prev p (pair 0.0 0.0))]
  (str p.first "/" p.second))
```

```fuga clean value=gpu<1.0|2.0>,gpu<2.0|2.0>,gpu<3.0|3.0>,gpu<4.0|4.0>
(let [t (+ (prev t 0) 1)
      ps (for-each [p (prev ps (pool Float :capacity 2 :init (fn [i] (float i))))]
           (if (and (= t 2) (= p 2.0)) (/ 0.0 0.0) (+ p 1.0)))]
  ps)
```

## Modell

```python
IN_ORDER = {Raster: 'texels', Case: 'payload', Curve: 'vertices', Mesh: 'vertices', Anim: 'keys', Score: 'clips'}     # class -> where its parts stand, one behind the other
BY_NAME = {Record: 'fields', Layers: 'fields', MapValue: 'entries'}                                   # class -> where its parts stand, each with its name or its key


def opened(value):
    """The parts of a value that count one by one, each with its place in it (FINITE-11); None for one that counts as a
    whole: a number, a vector, a colour, and what holds no number."""
    kind = type(value)
    if kind is Items:
        return list(enumerate(value))
    if kind is Score:
        return [(field_of_clip(clip, 'nr'), clip) for clip in value.clips]    # SCORE-41
    if kind in IN_ORDER:
        return [((value.name, k) if kind is Case else k, v) for k, v in enumerate(getattr(value, IN_ORDER[kind]))]
    if kind in BY_NAME:
        return list(getattr(value, BY_NAME[kind]))
    if kind is PairValue:
        return [('first', value.first), ('second', value.second)]
    if kind is Pool:
        return [((i, value.fills.count(i)), v) for i, v in enumerate(value.places) if v is not EMPTY]
    return None


def with_parts(value, parts):
    """The value with these parts at the places of its own (opened)."""
    kind = type(value)
    if kind is Items:
        return Items(parts)
    if kind in IN_ORDER:
        return replace(value, **{IN_ORDER[kind]: tuple(parts)})
    if kind in BY_NAME:
        return replace(value, **{BY_NAME[kind]: tuple((name, v) for (name, _), v in zip(getattr(value, BY_NAME[kind]), parts))})
    if kind is PairValue:
        return PairValue(*parts)
    parts = iter(parts)
    return replace(value, places=tuple(v if v is EMPTY else next(parts) for v in value.places))


def singles(value):
    """The parts that count as a whole, at any depth."""
    parts = opened(value)
    if parts is None:
        yield value
    for _, part in parts or ():
        yield from singles(part)


def part_by_part(value, other, leaf):
    """The value with leaf(part, counterpart) for each of its singles: the counterpart is what other has at the same place,
    None for nothing."""
    parts = opened(value)
    if parts is None:
        return leaf(value, other)
    there = counterparts(other, value)
    after = [part_by_part(v, there.get(where), leaf) for where, v in parts]
    return value if all(a is v for a, (where, v) in zip(after, parts)) else with_parts(value, after)
```
