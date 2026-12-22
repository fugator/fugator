---
type: rule
id: LIB-29
title: "`mix`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-29 `mix`

> `(mix a b w)` ist `(lerp a b w)`.

Satz N29 zu P10 ([[ADR-0088]]), für jeden Typ mit einer Instanz von `Lerp` ([[FADE-18]], [[FADE-19]], [[LIB-40]]).

```fuga clean value=2.5
(mix 0.0 10.0 0.25)
```

```fuga finding=E-TYP-12@1
(mix 1 2 0.5)
```

```fuga clean value=2.0
(let [v (mix (vec2 0.0 0.0) (vec2 2.0 4.0) 0.5)]
  v.y)
```

Über einem Raster kennt `mix` nur die Bibliothek:

```fuga clean open=library size=2x1
(mix (generate (rel 1.0) (fn [p] 0.0)) (generate (rel 1.0) (fn [p] 1.0)) 0.5)
```

Der Prüfer hält schon an, wo er das Raster sieht, auch wo niemand den Wert braucht:

```fuga clean open=library size=2x1
(let [m (mix (generate (rel 1.0) (fn [p] 0.0)) (generate (rel 1.0) (fn [p] 1.0)) 0.5)]
  1)
```

## Modell

```python
MIX = Signature('mix', [Con('t'), Con('t'), FLOAT], {}, Con('t'), {'t': Con('t')}, [('Lerp', 't')])
library_calls('mix')


@typer('mix')
def type_mix(node, t):
    result = call_with(MIX, node, t)

    def raster():
        if is_raster(seen(result, t)):
            leave_open(t.facts, 'library', f'mix über einem Raster in Zeile {node.line}')
    t.known(result, raster)
    return result


@form('mix')
def eval_mix(node, env, run):
    """What lerp gives (FADE-18); over a raster the checker did not see, a value on the GPU too, the model stops, as at
    the other names of ADR-0088 (library_values in 73-library)."""
    value = FORMS['lerp'](node, env, run)
    if isinstance(value, Raster):
        not_modelled('library', f'mix über einem Raster in Zeile {node.line}')
    return value
```
