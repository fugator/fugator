---
type: rule
id: MATH-30
title: "`noise2` und `noise3`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-30 `noise2` und `noise3`

> `(noise2 p)` nimmt einen `Vec2`, `(noise3 p)` einen `Vec3`, und beide geben eine `Float`.

Satz N25 zu Karte 2 und P10, P11 ([[ADR-0107]]), mit der Antwort A der Karte 2, die Johannes beim zweiten Zeigen der Karte wählte: „A: Gradientenrauschen, -1 bis 1“. Rauschen ist eine glatte Zufallsfunktion des Orts; wie es rechnet, sagen [[MATH-31]] bis [[MATH-37]]. Zwei Namen bleiben es, weil der Korpus `noise2` schreibt (W2).

```fuga clean value=0.25
(noise2 (vec2 0.5 0.5))
```

```fuga clean value=0.25
(noise3 (vec3 0.5 0.5 0.5))
```

SZ-16 lässt so jeden Punkt eines Strichs zittern, `:offset (fn [s p u] (* 0.02 (control wobble) (noise2 (+ (* p 4.0) t))))`; mit `wobble` 0.8, am Punkt (0.1, 0.2) und bei t = 0:

```fuga clean value=0.3483576774597168
(noise2 (vec2 0.4 0.8))
```

```fuga clean value=0.005573722999542952
(* 0.02 0.8 (noise2 (+ (* (vec2 0.1 0.2) 4.0) 0.0)))
```

```fuga finding=E-TYP-09@1
(noise2 0.5)
```

```fuga finding=E-TYP-09@1
(noise3 (vec2 0.5 0.5))
```

Ein Raster ohne Ort gibt es nicht: `:scale` ist kein Parameter ([[DEFOP-34]]). 24-delegates schreibt darum den Ort aus:

```fuga finding=E-AUFRUF-01@1
(noise2 :scale 2.0 :seed 1)
```

```fuga finding=E-AUFRUF-01@1
(noise2 (vec2 0.5 0.5) :scale 2.0)
```

Über einem Raster kennt nur die Bibliothek, was herauskommt, wie bei den anderen Namen des Kapitels; das Modell hält dort an, auch in einem `fn`, den niemand ruft, und auch, wo das Raster hinter `:seed` steht:

```fuga clean open=library
(let [f (fn [] (noise2 (generate (vox 2 1 1) (fn [p] (vec2 0.5 0.5)))))]
  1)
```

```fuga clean open=library
(let [f (fn [] (noise2 (vec2 0.5 0.5) :seed (generate (vox 2 1 1) (fn [p] 1))))]
  1)
```

## Modell

```python
@typer('noise2', 'noise3')
def type_noise(node, t):
    head = node.items[0].text
    return always(head, named_types(head, node, t, WANTED[head], {':seed': INT}), t)


ALWAYS.update({'noise2': FLOAT, 'noise3': FLOAT})
WANTED.update({'noise2': (VEC2,), 'noise3': (VEC3,)})


@form('noise2')
@form('noise3')
def eval_noise(node, env, run):
    (p,), options = named_values(node, env, run)
    return noise_at(p, seed_of(options))
```
