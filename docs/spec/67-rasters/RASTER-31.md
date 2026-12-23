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

Was der Körper für einen Texel ergibt, ist der Texel, auch wo es ein Wert auf der GPU ist, wie beim Delegate von `generate` ([[RASTER-09]]):

```fuga clean value=2x1x1[3.0;3.0]
(defop mehr [(x Float)] -> Float
  (+ x (sum (generate (vox 2 1 1) (fn [p] x)))))
(mehr (generate (vox 2 1 1) (fn [p] 1.0)))
```

Ohne Raster ruft es sich wie jedes `defop`:

```fuga clean value=1.5
(defop halb [(x Float)] -> Float (* x 0.5))
(halb 3.0)
```

Ein Operator mit Zustand ist `E-LIFT-02` ([[GPU-31]]). Einer mit einem Delegate als Parameter, einem Parameter vom Typ einer Funktion ([[FN-27]]), wird nicht geliftet und passt nicht zum Raster; welcher Befund dort gilt, sagen die Typen der Raster, und das Modell hält an (Kasten `raster-signatures` in [[67-rasters]]). Ebenso bei jedem anderen Typ als `Int`, `Float` und `Bool` an einem Parameter oder am Ergebnis, etwa einem String, einem Record oder einem Enum. Ein String ist kein Texel-Typ, aber welcher Befund dort gilt, sagen erst die Typen der Raster; ein Enum ohne Payload ist nach dem Satz einer, doch ein Raster aus Fällen oder aus Records kennt das Modell nicht, dort ist ein Texel eine Zahl oder ein `Bool` ([[RASTER-09]], [[RASTER-69]]):

```fuga clean open=raster-signatures size=2x2
(defop wende [(x Float) (f (Fn [Float] Float))] -> Float (f x))
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (wende a (fn [x] x)))
```

Ohne Raster ruft er sich wie jedes `defop`:

```fuga clean value=2.0
(defop wende [(x Float) (f (Fn [Float] Float))] -> Float (f x))
(wende 2.0 (fn [x] x))
```

```fuga clean open=raster-signatures size=2x1
(defop f [(x Float) (s String)] -> Float x)
(f (generate (rel 1.0) (fn [p] 1.0)) "a")
```

```fuga clean open=raster-signatures size=2x1
(defrecord R (v Float))
(defop f [(x Float)] -> R (R :v x))
(f (generate (rel 1.0) (fn [p] 1.0)))
```

Wo ein Texel nicht den Typ seines Parameters hat, gilt ein Befund der Typen, den der Prüfer am Raster nicht sieht; das Modell hält an:

```fuga clean open=raster-signatures size=2x1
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

Vor [[ADR-0063]] stand hier dieses Beispiel mit `(Fn Float Float)` und hielt an `function-values`; der Typ einer Funktion ist `(Fn [A] B)` ([[FN-28]]):

```fuga finding=E-TYP-03@1 size=2x2
(defop wende [(x Float) (f (Fn Float Float))] -> Float (f x))
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (wende a (fn [x] x)))
```

## Modell

```python
class Lifted(Operator):
    """A defop over numbers and Bool takes rasters as well: it computes texel by texel (Z2). Its arguments got their
    types from the checker, but not where they are rasters (box raster-signatures): there the model looks at each
    texel, and where it is not of the type of its parameter, it stops."""

    def __call__(self, args, run, call):
        declared = {p.items[0].text: p.items[1].text for p in typed_params(self.node)}

        def compute(values):
            inst = instance(self.node, call)
            for before in CALLING:                       # first, as at any call: a default may call the operator again (PURE-30)
                before(inst, self.env)
            for name, value in arguments(inst, values, self.env, run).items():
                if kind(value) != declared[name]:
                    not_modelled('raster-signatures', f'der Aufruf in Zeile {call.line} gibt {name} ein Texel {show_value(value)}')
            result = Operator.__call__(self, values, run, call)
            return texel_value(result, call) if any(isinstance(a, Raster) for a in args) else result
        return over_texels(args, compute, f'der Aufruf in Zeile {call.line}')


class NotLifted(Operator):
    """Any other defop the model does not lift: one with a delegate is not lifted (the sentence); which finding a
    raster gives there, and whether a record or an enum is a texel type there, the types of rasters say (box
    raster-signatures)."""

    def __call__(self, args, run, call):
        if any(isinstance(a, Raster) for a in args):
            not_modelled('raster-signatures', f'der Aufruf in Zeile {call.line} gibt einem Operator, den das Modell nicht liftet, ein Raster')
        return Operator.__call__(self, args, run, call)


def typed_params(node):
    """The parameters of a defop, positional and named, each as (name type ...); none where they are not written so (DEFOP-01)."""
    positional, named = param_parts(defop_parts(node)[1]) or ((), ())
    return [*positional, *(p for _, p in named)]


def liftable(node):
    """Are the types of the parameters and of the result of the defop written as Int, Float or Bool?"""
    types = [p.items[1] for p in typed_params(node)] + [defop_parts(node)[2]]
    return all(is_name(x) and x.text in ('Int', 'Float', 'Bool') for x in types)


def lifted_operators(trees, env):
    for name, value in list(env.values.items()):
        if type(value) is Operator:
            env.values[name] = (Lifted if liftable(value.node) else NotLifted)(value.node, value.env)


DEFINED.append(lifted_operators)
```
