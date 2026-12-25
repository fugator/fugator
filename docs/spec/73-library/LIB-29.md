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

Über Rastern mischt `mix` wie `lerp` Texel für Texel ([[IFACE-36]]):

```fuga clean value=2x1[0.5;0.5] size=2x1
(mix (generate (rel 1.0) (fn [p] 0.0)) (generate (rel 1.0) (fn [p] 1.0)) 0.5)
```

Der Prüfer hält schon an, wo er das Raster sieht, auch wo niemand den Wert braucht:

```fuga clean value=1 size=2x1
(let [m (mix (generate (rel 1.0) (fn [p] 0.0)) (generate (rel 1.0) (fn [p] 1.0)) 0.5)]
  1)
```

## Modell

```python
MIX = Signature('mix', [Con('t'), Con('t'), FLOAT], {}, Con('t'), {'t': Con('t')}, [('Lerp', 't')])
library_calls('mix')
MIXING.append('mix')


@typer('mix')
def type_mix(node, t):
    return call_method(MIX, node, t)


@form('mix')
def eval_mix(node, env, run):
    """What lerp gives (FADE-18)."""
    return FORMS['lerp'](node, env, run)
```
