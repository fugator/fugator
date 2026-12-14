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

Ein Operator mit Zustand ist `E-LIFT-02` ([[GPU-31]]). Einer mit einem Delegate als Parameter wird nicht geliftet und passt nicht zum Raster; eine Funktion als Argument eines `defop` kennt das Modell schon nicht (Kasten `function-values` in [[50-fn]]):

```fuga clean open=function-values size=2x2
(defop wende [(x Float) (f (Fn Float Float))] -> Float (f x))
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (wende a (fn [x] x)))
```

## Modell

```python
@dataclass
class Lifted:
    """A defop that takes rasters as well: it computes texel by texel (Z2)."""
    operator: object

    def __call__(self, args, run, call):
        return over_texels(args, lambda values: self.operator(values, run, call), f'der Aufruf in Zeile {call.line}')


def lifted_operators(trees, env):
    for name, value in list(env.values.items()):
        if isinstance(value, Operator):
            env.values[name] = Lifted(value)


DEFINED.append(lifted_operators)
```
