---
type: rule
id: MATH-38
title: "`fbm`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-38 `fbm`

> `(fbm p)` ist mit `noise2` über einen `Vec2` und mit `noise3` über einen `Vec3` die Summe von 0.5^k mal dem Rauschen an `p`·2^k mit dem Seed seed + k für k von 0 bis n − 1, von k = 0 an addiert, geteilt durch die Summe der 0.5^k und begrenzt wie in N32.

Satz N33 zu W2 und P12 ([[ADR-0107]]); N32 ist [[MATH-37]], n gibt [[MATH-39]]. Jede Oktave ist doppelt so fein und halb so stark wie die vorige und hat den nächsten Seed, damit die Oktaven nicht am Ursprung übereinanderliegen; seed + k rechnet wie `+` mit zwei `Int` ([[NUM-03]]). Mit fünf Oktaven ist die Summe der Stärken 1.9375. Wie `length` geht der eine Name über `Vec2` und `Vec3` durch die Tabelle der Bibliothek (W2).

Bei (0.5, 0.5) trägt nur die erste Oktave, 0.25 ([[MATH-35]]); die anderen liegen auf Gitterpunkten:

```fuga clean value=0.12903225421905518
(fbm (vec2 0.5 0.5))
```

```fuga clean value=0.12903225421905518
(fbm (vec3 0.5 0.5 0.5))
```

```fuga clean value=0.20775586366653442
(fbm (vec2 0.3 0.7))
```

SZ-05 rechnet Wolken mit `(fbm (vec3 (* 3.0 p.uv) (* 0.1 t)))`; in der Mitte des Bilds bei t = 0:

```fuga clean value=-0.17204301059246063
(fbm (vec3 1.5 1.5 0.0))
```

Die Zahl der Oktaven steht hinter ihrem Namen, nicht als zweites Argument ([[MATH-39]]):

```fuga finding=E-AUFRUF-01@1
(fbm (vec2 0.5 0.5) 3)
```

```fuga finding=E-TYP-09@1
(fbm 0.5)
```

```fuga finding=E-TYP-09@1
(fbm (ivec2 1 1))
```

## Modell

```python
@typer('fbm')
def type_fbm(node, t):
    args = named_types('fbm', node, t, (ANY,), {':seed': INT, ':octaves': INT})
    if args:
        (point, *_), (written, *_) = args, call_parts(node)[0]
        alone = Seq('(', (node.items[0], written), node.line, node.path)
        waiting_type(alone, t, [point], lambda: vector_type('fbm', [point], alone, t))
    return always('fbm', args, t)


ALWAYS['fbm'] = FLOAT


def octaves_sum(p, seed, n):
    terms = [f_times(0.5 ** k, noise_at(like(p, [f_times(c, 2.0 ** k) for c in components(p)]), BASE['+'](seed, k)))
             for k in range(n)]
    total, strength = terms[0], 1.0
    for k in range(1, n):
        total, strength = f_plus(total, terms[k]), f_plus(strength, 0.5 ** k)
    return bounded_noise(f_over(total, strength))


@form('fbm')
def eval_fbm(node, env, run):
    (p,), options = named_values(node, env, run)
    one_kind('fbm', (p,), ('Vec2', 'Vec3'))
    return octaves_sum(p, seed_of(options), octave_count(options))
```
