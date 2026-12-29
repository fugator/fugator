---
type: rule
id: IFACE-28
title: "Records mischen"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# IFACE-28 Records mischen

> `(derive Lerp T)` mischt zwei Records Feld für Feld, jedes Feld mit dem `Lerp` seines Typs.

Satz N58 zu W4 ([[ADR-0112]]).

```fuga clean value=1.0
(defrecord L (x Float) (p Vec2))
(derive Lerp L)
(let [m (mix (L :x 0.0 :p (vec2 0.0 0.0)) (L :x 1.0 :p (vec2 2.0 4.0)) 0.5)] m.p.x)
```

```fuga clean value=2.0
(defrecord L (x Float) (p Vec2))
(derive Lerp L)
(let [m (mix (L :x 0.0 :p (vec2 0.0 0.0)) (L :x 1.0 :p (vec2 2.0 4.0)) 0.5)] m.p.y)
```

Ein Feld mit einem eigenen Record mischt mit dessen `Lerp`:

```fuga clean value=0.25
(defrecord A (x Float))
(defrecord B (a A))
(derive Lerp A)
(derive Lerp B)
(let [m (lerp (B :a (A :x 0.0)) (B :a (A :x 1.0)) 0.25)] m.a.x)
```

Auch `xfade` mischt so ([[FADE-17]]):

```fuga clean value=1.0,1.0,1.25,1.5,2.3333332538604736,4.0,4.0
(defenum Drei (A) (B) (C))
(defrecord L (x Float))
(derive Lerp L)
(let [t (+ (prev t 0) 1)
      d (if (< t 3) (A) (if (< t 5) (B) (C)))
      m (xfade d :time 0.06666667 ((A) (L :x 1.0)) ((B) (L :x 2.0)) ((C) (L :x 4.0)))]
  m.x)
```

Ein Record mit einem Feld, das nicht mischt, bekommt seine Instanz von Hand; sie sagt, wann das Feld springt (W4):

```fuga clean value=true
(defenum Form (Kreis) (Stern))
(defrecord Look (hell Float) (form Form))
(instance Lerp Look
  (lerp [a b w] (Look :hell (lerp a.hell b.hell w) :form (if (< w 0.5) a.form b.form))))
(let [m (lerp (Look :hell 0.0 :form (Kreis)) (Look :hell 1.0 :form (Stern)) 0.75)]
  (and (= m.hell 0.75) (= m.form (Stern))))
```

Über einem Raster aus Records mischt es Texel für Texel ([[FADE-52]]), auch mit einem Raster als Gewicht:

```fuga clean value=2x1[0.25;0.75] size=2x1
(defrecord L (x Float))
(derive Lerp L)
(let [m (lerp (fill (rel 1.0) (L :x 0.0)) (fill (rel 1.0) (L :x 1.0)) (generate (rel 1.0) (fn [p] p.uv.x)))]
  m.x)
```

An einem Feld gilt die Instanz seines Typs, auch eine eigene:

```fuga clean value=2
(defrecord Stufe (n Int))
(defrecord B (s Stufe))
(instance Lerp Stufe (lerp [a b w] (if (< w 0.5) a b)))
(derive Lerp B)
(let [m (lerp (B :s (Stufe :n 1)) (B :s (Stufe :n 2)) 0.5)] m.s.n)
```

Ebenso in einem Element eines `for-each` in einem generischen `defop` ([[IFACE-11]]); die Instanz gibt den zweiten Wert:

```fuga clean value=[3|3]
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] b))
(defop mitten [(xs (List s)) (y s)] -> (List s) :where [(Lerp s)]
  (for-each [x xs] (mix x y 0.5)))
(for-each [p (mitten [(Stufe :n 1) (Stufe :n 2)] (Stufe :n 3))] p.n)
```

Ein Record, der sich selbst enthält, hat seinen eigenen Fehler ([[TYPE-11]]); in seinen Feldern sucht der Prüfer keine Instanz ohne Ende:

```fuga finding=E-TYP-15@1,E-TYP-09@3,W-HINWEIS-01@3
(defrecord R (r R))
(derive Lerp R)
(for-each [x [1 2] :key x] (mix (R :r 1) (R :r 1) 0.5))
```

## Modell

```python
MIX = [None]              # how the library mixes two values of one of its types (63-transitions: lerp)


@functools.lru_cache(maxsize=32)
def fields_in(trees):
    """For the run: the types of the fields of each record of the program."""
    return typing(gather(trees)).facts.notes['fields']


def interpolated(typ, a, b, w, node, env, run):
    """(lerp a b w) at a type: as an instance the program writes computes it; a record with (derive Lerp …) field by
    field, a pair part by part (DATA-07), a raster in a field texel by texel; anything else as the library mixes it (FADE-18)."""
    trees = env.values[PROGRAM]
    table = instances_in(trees)[1]
    inst = table.get(('Lerp', show_type(typ))) if shape(typ) else instance_for('Lerp', typ, table)    # one for the raster itself, or below for its texels
    if inst is not None:
        own = Env({}, {})
        for define in DEFINED:
            define(trees, own)
        bind_holes(env.values.get(HOLES, ()), own)
        method = instance_parts(inst)[2][0][0]
        return Bound(method, own, trees).__call__([a, b, w], run, node)    # .__call__: calling the object counts three times in Python 3.13, too often on Windows for 1000 calls
    if shape(typ):                                        # IFACE-37
        return OVER_TEXELS[0]([a, b], lambda texels: interpolated(typ.args[0], *texels, w, node, env, run), 'lerp', node, run)
    if isinstance(a, Record):
        return Record(a.name, tuple((f, interpolated(fields_in(trees)[a.name][f], x, y, w, node, env, run))
                                    for (f, x), (_, y) in zip(a.fields, b.fields)))
    if isinstance(a, PairValue):
        return PairValue(*(interpolated(part, x, y, w, node, env, run)
                           for part, x, y in zip(typ.args, (a.first, a.second), (b.first, b.second))))
    return MIX[0](a, b, w)
```
