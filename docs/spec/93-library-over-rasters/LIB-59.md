---
type: rule
id: LIB-59
title: "Reine Namen der Bibliothek über Rastern"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# LIB-59 Reine Namen der Bibliothek über Rastern

> Ein reiner Name der Bibliothek außer `lerp` und `mix` wird an einem Aufruf über Raster geliftet, wenn er dort nur Texel-Typen nimmt und gibt.

Satz N4, die Antwort „A: Ja, Bildpunkt für Bildpunkt“ auf Karte K2 ([[ADR-0111]]). `lerp` und `mix` hebt [[IFACE-36]]. Geliftet wird wie ein eigener Texel-Operator ([[RASTER-30]], [[RASTER-31]]). `a` ist `[0.25 0.75]`:

```fuga clean value=2x1[0.5;0.75] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (max a 0.5))
```

```fuga clean value=2x1[false;true] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (> a 0.5))
```

```fuga clean value=2x1[779189145;56370892] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (hash a))
```

```fuga clean value=2x1[5.0;5.0] size=2x1
(length (generate (rel 1.0) (fn [p] (vec2 3.0 4.0))))
```

Das Nachleuchten der Show in `projekt/lib/fx.fuga`, bei 1 × 1 mit `halt` 0.5, erst ein weißes Bild und danach schwarze; gezeigt ist das Rot:

```fuga finding=W-HINWEIS-39@4 value=1x1[1.0],1x1[0.5],1x1[0.25] size=1x1 ticks=3
(defop nachleuchten [(src (Texture Color)) (halt Float)] -> (Texture Color)
  (let [x (max src (* halt (prev x (fill (size-of src) (rgb 0 0 0)))))] x))
(let [t (+ (prev t 0) 1)
      bild (nachleuchten (fill (rel 1.0) (if (= t 1) (rgb 1.0 1.0 1.0) (rgb 0.0 0.0 0.0))) 0.5)]
  bild.r)
```

Mit `halt` 0.9 zeigt sich, dass das Bild in 16 Bit liegt ([[RASTER-51]]):

```fuga finding=W-HINWEIS-39@4 value=1x1[1.0],1x1[0.89990234375],1x1[0.81005859375],1x1[0.72900390625] size=1x1 ticks=4
(defop nachleuchten [(src (Texture Color)) (halt Float)] -> (Texture Color)
  (let [x (max src (* halt (prev x (fill (size-of src) (rgb 0 0 0)))))] x))
(let [t (+ (prev t 0) 1)
      bild (nachleuchten (fill (rel 1.0) (if (= t 1) (rgb 1.0 1.0 1.0) (rgb 0.0 0.0 0.0))) 0.9)]
  bild.r)
```

Ein Wert auf der GPU mit null Dimensionen ist auch ein Raster, wie an der Belichtung in `32-scopes`, und auch der Wert einer Angabe darf eines sein:

```fuga clean value=gpu[0.36000001430511475] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (/ 0.18 (max (mean a :else 0.0) 0.001)))
```

```fuga clean value=2x1[0.2107616662979126;0.8596850037574768] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.px.x))]
  (random 3 :seed a))
```

Zwei Raster brauchen dieselbe Größe ([[RASTER-22]]), und die Typen sind die eines Aufrufs an einem Texel:

```fuga finding=E-GROESSE-01@1 size=2x1
(max (generate (rel 1.0) (fn [p] 1.0)) (generate (rel 0.5) (fn [p] 1.0)))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (sqrt (> a 0.5)))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (length a))
```

Gemeint ist der Aufruf, nicht der Name: `hash` nimmt auch einen `String`, aber neben einem String wird nicht geliftet, und was etwas anderes gibt als einen Texel-Typ, wird es nie:

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (random "a" :seed (floor-int a)))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (seconds a))
```

Auch die Records der Bibliothek sind Texel-Typen, wenn ihre Felder es sind ([[RASTER-31]], [[POSE-02]], [[POSE-05]]), und so werden `cross`, `turn`, `pose`, `place`, `compose` und `invert` geliftet; `project` gibt eine `Option` und wird es nicht:

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [a (generate (rel 1.0) (fn [p] (vec3 p.uv.x 0.0 0.0)))
      k (cross a (vec3 0.0 1.0 0.0))]
  k.z)
```

```fuga clean value=2x1[1.25;1.75] size=2x1
(let [a (generate (rel 1.0) (fn [p] (vec3 p.uv.x 0.0 0.0)))
      o (place (pose :pos (vec3 1.0 0.0 0.0)) a)]
  o.x)
```

```fuga clean value=2x1[0.0;0.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] (vec3 p.uv.x 0.0 0.0)))
      e (pose :pos a :rot (turn (vec3 0.0 1.0 0.0) (generate (rel 1.0) (fn [p] 0.0))))
      o (compose e (invert e))
      q o.pos]
  q.x)
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv))]
  (project a (pose)))
```

Neben einer Liste ist ein Raster falsch, denn eine Liste ist kein Texel, und wird die Liste selbst nicht genommen, ist auch sie ein Befund:

```fuga finding=E-TYP-06@1,E-TYP-09@2 size=2x1
(clamp [1.0]
  (fill (rel 1.0) 1.0) 1.0)
```

Ein `fn`, den noch niemand benutzt, hat keine Gestalt ([[FN-08]]), und sein Parameter kann ein Raster sein, also auch, was ein gelifteter Name aus ihm rechnet:

```fuga clean value=1 size=2x1
(let [f (fn [r] (texel (sin r) (ivec2 0 0)))]
  1)
```

```fuga clean value=1 size=2x1
(let [f (fn [r] (+ (mean (sin r) :else 0.0) 1))]
  1)
```

```fuga clean value=1 size=2x1
(let [f (fn [r] (if true (sin r) (fill (rel 1.0) 1.0)))]
  1)
```

```fuga clean value=1 size=2x1
(let [f (fn [r] (lerp 2.0 r (fill (rel 1.0) 1.0)))]
  1)
```

Ist schon eine Textur oder ein Volumen dabei, steht fest, was herauskommt, was immer der Parameter ist ([[RASTER-26]]):

```fuga finding=E-TYP-09@1 size=2x1
(let [f (fn [r] (if true (+ (sin r) (fill (vox 2 1 1) 1.0)) (fill (rel 1.0) 1.0)))]
  1)
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (fill (rel 1.0) 1.0)
      f (fn [r] (fill (rel 1.0) (min a r)))]
  1)
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (fill (rel 1.0) 1.0)
      f (fn [r] (mean (= r a) :else 2))]
  1)
```

Ein Wert auf der GPU sagt es nicht, denn neben ihm kann der Parameter eine Textur sein:

```fuga clean value=1 size=2x1
(let [m (mean (fill (rel 1.0) 1.0) :else 0.0)
      f (fn [r] (mean (min r m) :else 0.0))]
  1)
```

Was von den Texeln feststeht, bleibt, und eine Zahl ohne Punkt ist auch hier ein `Int` ([[NUM-08]], [[FADE-20]]):

```fuga finding=E-TYP-12@1 size=2x1
(let [f (fn [r] (lerp 2 r 0.5))]
  1)
```

Der Gebrauch von `r` sagt, dass es ein Raster aus `Float` ist oder ein `Float`; zu einem Raster aus `Bool` passt er nie, darum ist es kein `E-TYP-10`:

```fuga finding=E-TYP-09@3 size=2x1
(let [a (fill (rel 1.0) 1.0)
      f (fn [r] (= r (pow r 2.0)))]
  (f (f a)))
```

Auch wo der Parameter selbst daneben steht:

```fuga clean value=1 size=2x1
(let [f (fn [r c] (texel (if c r (sin r)) (ivec2 0 0)))]
  1)
```

Eine Sammlung kommt nie heraus, ob ein Raster oder ein Wert:

```fuga finding=E-TYP-07@1 size=2x1
(let [f (fn [r] (for-each [x (sin r)] x))]
  1)
```

## Modell

```python
OVER_RASTERS = ('and', 'or', '>', '<=', '>=', 'not=', 'min', 'max', 'clamp', 'abs', 'sqrt', 'floor', 'ceil', 'round', 'fract',
                'floor-int', 'ceil-int', 'round-int', 'int', 'float', 'vec2', 'vec3', 'ivec2', 'ivec3', 'rgb', 'rgba', 'dot',
                'length', 'distance', 'normalize', 'over', 'hash', 'hash-float', 'random', 'random2', 'random3', 'sin', 'cos',
                'tan', 'asin', 'acos', 'atan', 'atan2', 'exp', 'log', 'pow', 'unit-circle', 'angle-of', 'rotate',
                'limit-length', 'smoothstep', 'step', 'noise2', 'noise3', 'fbm', 'fade', 'shift-hue', 'luma', 'gradient-map',
                'cross', 'turn', 'pose', 'place', 'compose', 'invert', 'ease-in', 'ease-out', 'ease-in-out')


def values_in(node):
    """The arguments of a call and the values of its options."""
    return [a for a in node.items[1:] if not is_keyword(a)]


def typed_over_rasters(typer):
    """The typer of the name sees of each raster the type of its texels; what it gives is the type of one texel (lifted)."""
    def typed(node, t):
        places = [a.path for a in values_in(node)]
        whole = [type_of(a, t) for a in values_in(node)]
        texels = {path: texel_view(got, t) for path, got in zip(places, whole)}
        t.given.update(texels)
        t.types.update(texels)
        result = typer(node, t)
        t.types.update(zip(places, whole))
        for path in places:
            del t.given[path]
        only_beside_texels(zip(whole, values_in(node)), whole, node, t)
        return per_texel(result, whole, node, t)
    return typed


def computed_over_rasters(compute):
    """The call over rasters computes texel by texel: its arguments once, then the name for the values at each texel,
    each under a name no Fuga name looks like."""
    def over(node, env, run):
        names = [f'Texel {k}' for k in range(len(values_in(node)))]
        atoms = iter([Atom(name, a.line, a.path) for name, a in zip(names, values_in(node))])
        call = Seq(node.open, node.items[:1] + tuple(a if is_keyword(a) else next(atoms) for a in node.items[1:]), node.line, node.path)
        return over_texels([evaluate(a, env, run) for a in values_in(node)],
                           lambda values: compute(call, Env({**env.values, **dict(zip(names, values))}, env.places), run), node.items[0].text)
    return over


for name in OVER_RASTERS:
    TYPERS[name] = typed_over_rasters(TYPERS[name])
    FORMS[name] = computed_over_rasters(FORMS[name])
```
