---
type: rule
id: RASTER-31
title: "Nur Texel-Operatoren werden geliftet"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# RASTER-31 Nur Texel-Operatoren werden geliftet

> Über Raster geliftet werden nur Texel-Operatoren: reine Operatoren nur über Texel-Typen (feste Größe aus Zahlen, Enums ohne Payload), ohne Raster-Parameter und ohne Delegates.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Nur Texel-Operatoren: rein, nur Texel-Typen (feste Größe aus Zahlen, Enums ohne Payload), keine Raster-Parameter, keine Delegates.“, mit der Quelle E9 Regel 7. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E9 Regel 7, wörtlich ([[ADR-0058]], Z1.27). Ein `defop` über Texel-Typen nimmt auch Raster und rechnet Texel für Texel:

```fuga clean value=2x2[0.5;1.0|1.5;2.0] size=2x2
(defop halb [(x Float)] -> Float (* x 0.5))
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (halb a))
```

Der Körper läuft dabei je Texel, also im GPU-Körper, und dort entsteht kein Raster ([[GPU-83]]):

```fuga finding=E-GPU-04@3
(defop mehr [(x Float)] -> Float
  (+ x (sum (generate (vox 2 1 1) (fn [p] x)))))
(mehr (generate (vox 2 1 1) (fn [p] 1.0)))
```

Ohne Raster ruft es sich wie jedes `defop`:

```fuga clean value=1.5
(defop halb [(x Float)] -> Float (* x 0.5))
(halb 3.0)
```

Ein Operator mit Zustand ist `E-LIFT-02` ([[GPU-31]]). Einer mit einem Delegate als Parameter, einem Parameter vom Typ einer Funktion ([[FN-27]]), wird nicht geliftet und passt nicht zum Raster; das ist `E-TYP-09`:

```fuga finding=E-TYP-09@3 size=2x2
(defop wende [(x Float) (f (Fn [Float] Float))] -> Float (f x))
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (wende a (fn [x] x)))
```

Ohne Raster ruft er sich wie jedes `defop`:

```fuga clean value=2.0
(defop wende [(x Float) (f (Fn [Float] Float))] -> Float (f x))
(wende 2.0 (fn [x] x))
```

Ebenso bei einem Parameter oder einem Ergebnis, das kein Texel-Typ ist ([[RASTER-90]]), etwa einem `String`:

```fuga finding=E-TYP-09@2 size=2x1
(defop f [(x Float) (s String)] -> Float x)
(f (generate (rel 1.0) (fn [p] 1.0)) "a")
```

Auch ein Schlüsselwort ist keiner; der Fehler steht am Raster, nicht an der Zahl daneben:

```fuga finding=E-TYP-09@2 size=2x1
(lerp :a
  (generate (rel 1.0) (fn [p] 1.0))
  0.5)
```

Ein Record aus Texel-Typen ist einer, ebenso ein Enum ohne Payload:

```fuga clean value=2x1[1.0;1.0] size=2x1
(defrecord R (v Float))
(defop f [(x Float)] -> R (R :v x))
(let [r (f (generate (rel 1.0) (fn [p] 1.0)))]
  r.v)
```

```fuga clean value=2x1[(Hell);(Dunkel)] size=2x1
(defenum Look (Hell) (Dunkel))
(defop tausche [(x Look)] -> Look (match x ((Hell) (Dunkel)) ((Dunkel) (Hell))))
(tausche (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (Dunkel) (Hell)))))
```

Der Texel muss den Typ des Parameters haben, wie am einzelnen Wert:

```fuga finding=E-TYP-09@2 size=2x1
(defop f [(x Int)] -> Int (* x 2))
(f (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean value=2x1[2;2] size=2x1
(defop f [(x Int)] -> Int (* x 2))
(f (generate (rel 1.0) (fn [p] 1)))
```

Sind die Parameter eines `defop` nicht so geschrieben, ist das `E-FORM-03` ([[DEFOP-01]]), und die Frage, ob er geliftet wird, stellt sich nicht. Der Prüfer liest den `defop` trotzdem, wo er den `:default` eines Controls rechnet:

```fuga finding=E-FORM-03@2
(Control c :default 0.0 :range [0 6])
(defop a [(p p Vec3)] -> 1 2)
1
```

Und wo er an einem Aufruf fragt, ob ein Wert auf der GPU den `defop` liftet:

```fuga finding=E-FORM-03@1
(defop f [(x Float Float)] -> Float x)
(f (generate (vox 2 1 1) (fn [p] 1.0)))
```

Ob ein Typ, den nur die Bibliothek kennt, ein Texel-Typ ist, weiß der Prüfer nicht. Er sagt dann auch nicht, der Körper sei der eines Aufrufs auf der GPU, in dem `generate` ein Fehler wäre ([[FIND-03]], [[GPU-29]]):

```fuga clean open=library
(defop f [(x Foo)] -> Int (let [a (generate (vox 2 1 1) (fn [p] 1.0))] 1))
(f (generate (vox 2 1 1) (fn [p] 1.0)))
```

```fuga finding=E-GPU-04@2
(defop f [(x Float)] -> Int (let [a (generate (vox 2 1 1) (fn [p] 1.0))] 1))
(f (generate (vox 2 1 1) (fn [p] 1.0)))
```

Vor [[ADR-0063]] stand hier dieses Beispiel mit `(Fn Float Float)` und hielt an `function-values`; der Typ einer Funktion ist `(Fn [A] B)` ([[FN-28]]):

```fuga finding=E-TYP-03@1 size=2x2
(defop wende [(x Float) (f (Fn Float Float))] -> Float (f x))
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (wende a (fn [x] x)))
```

## Modell

```python
class Lifted(Operator):
    """A defop that takes rasters as well: it computes texel by texel."""

    def __call__(self, args, run, call):
        there, given = run, [(run.types.get(written(e.path), ''), a) for e, a in zip(call.items[1:] if is_call(call) else (), args)]
        all_of([a for typ, a in given if typ.startswith(('(Texture ', '(Volume '))])      # also one of a parameter _: its size is that of the call (RASTER-30)
        args = [Raster((), (a,)) if isinstance(a, NoValue) and typ.startswith('(GpuValue ') else a for typ, a in given] + [*args[len(given):]]    # one of the GPU, too
        if any(isinstance(a, Raster) for a in args):     # lifted, its body is a GPU body (GPU-05)
            whole_kernel(call, run)
            there = in_gpu_body(run)
        return over_texels(args, lambda values: Operator.__call__(self, values, there, call), f'der Aufruf in Zeile {call.line}')


@functools.lru_cache(maxsize=32)
def texel_operators(trees):
    """The names of the defops that are lifted."""
    t = typing(gather(trees))
    return {t.signatures[node.path].name for node, b in t.facts.notes.get('defops', []) if node.path in t.signatures and texel_operator(t.signatures[node.path], t)}


def lifted_operators(trees, env):
    for name in texel_operators(tuple(trees)):
        env.values[name] = Lifted(env.values[name].node, env.values[name].env)


DEFINED.append(lifted_operators)
```
