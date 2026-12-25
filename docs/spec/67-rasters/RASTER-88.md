---
type: rule
id: RASTER-88
title: "Eine Typvariable hinter Texture, Volume und GpuValue"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-88 Eine Typvariable hinter Texture, Volume und GpuValue

> Hinter `Texture`, `Volume` und `GpuValue` steht eine Typvariable für einen Texel-Typ.

Satz N23 zu Punkt P3 ([[ADR-0111]], ohne Karte). `17-rauch` schreibt `(defop advect [(q (Volume t)) …] -> (Volume t) :where [(Lerp t)] …)`. Ein solcher Operator nimmt ein Raster und wird nicht geliftet; `t` ist der Typ der Texel:

```fuga clean value=2x1[0.75;0.25] size=2x1
(defop spiegel [(b (Texture t))] -> (Texture t)
  (generate (size-of b) (fn [p] (texel b (ivec2 (- (- p.size.x 1) p.px.x) p.px.y)))))
(spiegel (generate (rel 1.0) (fn [p] p.uv.x)))
```

```fuga clean value=2x1[(Dunkel);(Hell)] size=2x1
(defenum Look (Hell) (Dunkel))
(defop spiegel [(b (Texture t))] -> (Texture t)
  (generate (size-of b) (fn [p] (texel b (ivec2 (- (- p.size.x 1) p.px.x) p.px.y)))))
(spiegel (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (Hell) (Dunkel)))))
```

```fuga clean value=2x1x1[0.5;0.5]
(defop halbweg [(a (Volume t)) (b (Volume t))] -> (Volume t) :where [(Lerp t)]
  (generate (size-of a) (fn [p] (lerp (texel a p.px) (texel b p.px) 0.5))))
(halbweg (generate (vox 2 1 1) (fn [p] 0.0)) (generate (vox 2 1 1) (fn [p] 1.0)))
```

Für etwas anderes als einen Texel-Typ kann sie dort nicht stehen, auch nicht, wo sie zugleich allein steht:

```fuga finding=E-TYP-09@2 size=2x1
(defop voll [(b (Texture Float)) (w t)] -> (Texture t) (fill (size-of b) w))
(voll (generate (rel 1.0) (fn [p] 1.0)) "a")
```

```fuga finding=E-TYP-09@2 size=2x1
(defop voll [(w t)] -> (Texture t) (fill (rel 1.0) w))
(let [z voll] (z "a"))
```

```fuga clean value=2x1[2;2] size=2x1
(defop voll [(b (Texture Float)) (w t)] -> (Texture t) (fill (size-of b) w))
(voll (generate (rel 1.0) (fn [p] 1.0)) 2)
```

## Modell

```python
def texels_at_the_call(sig, fresh, node, t):
    """What a call gives such a type variable is a texel type."""
    for name in sorted(texel_variables_of(sig) & set(fresh)):
        t.known(fresh[name], lambda typ=fresh[name]: only_texels(typ, node, t))


ANSWERS.append(texels_at_the_call)
```
