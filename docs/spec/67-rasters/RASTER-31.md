---
type: rule
id: RASTER-31
title: "Nur Texel-Operatoren werden geliftet"
status: decided
source: "E9 Regel 7"
decisions:
  - "[[ADR-0058]]"
---
# RASTER-31 Nur Texel-Operatoren werden geliftet

> Nur Texel-Operatoren: rein, nur Texel-Typen (feste Größe aus Zahlen, Enums ohne Payload), keine Raster-Parameter, keine Delegates.

Der Satz aus E9 Regel 7, wörtlich ([[ADR-0058]], Z1.27). Ein `defop` über Texel-Typen nimmt auch Raster und rechnet Texel für Texel:

```fuga clean value=2x2[0.5;1.0|1.5;2.0] size=2x2
(defop halb [(x Float)] -> Float (* x 0.5))
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (halb a))
```

Ohne Raster ruft es sich wie jedes `defop`:

```fuga clean value=1.5
(defop halb [(x Float)] -> Float (* x 0.5))
(halb 3.0)
```

Ein Operator mit Zustand ist `E-LIFT-02` ([[GPU-31]]). Einer mit einem Delegate als Parameter, einem Parameter vom Typ einer Funktion ([[FN-27]]), wird nicht geliftet und passt nicht zum Raster; welcher Befund dort gilt, sagen die Typen der Raster, und das Modell hält an (Kasten `raster-signatures` in [[67-rasters]]):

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

## Modell

```python
class Lifted(Operator):
    """A defop that takes rasters as well: it computes texel by texel (Z2)."""

    def __call__(self, args, run, call):
        return over_texels(args, lambda values: Operator.__call__(self, values, run, call), f'der Aufruf in Zeile {call.line}')


class NotLifted(Operator):
    """A defop with a delegate is not lifted; which finding a raster there gives, the types of rasters say (box raster-signatures)."""

    def __call__(self, args, run, call):
        if any(isinstance(a, Raster) for a in args):
            not_modelled('raster-signatures', f'der Aufruf in Zeile {call.line} gibt einem Operator mit Delegate ein Raster')
        return Operator.__call__(self, args, run, call)


def with_delegate(node):
    """Has the defop a parameter whose type is a function (FN-27)?"""
    return any(isinstance(p, Seq) and is_call(p.items[1]) and p.items[1].items[0].text == 'Fn' for p in defop_parts(node)[1])


def lifted_operators(trees, env):
    for name, value in list(env.values.items()):
        if type(value) is Operator:
            env.values[name] = (NotLifted if with_delegate(value.node) else Lifted)(value.node, value.env)


DEFINED.append(lifted_operators)
```
