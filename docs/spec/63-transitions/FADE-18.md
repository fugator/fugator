---
type: rule
id: FADE-18
title: "`lerp` auf `Float`"
status: decided
decisions:
  - "[[ADR-0070]]"
---
# FADE-18 `lerp` auf `Float`

> `(lerp a b w)` auf `Float` ist `(1 − w) · a + w · b`, gerechnet als `(+ (* (- 1.0 w) a) (* w b))`.

Die Antwort A auf Karte 2 ([[ADR-0070]], F2). So schreibt WGSL `mix`; bei w = 0 ist das Ergebnis genau `a`, bei w = 1 genau `b`. Jeder Schritt rundet nach [[NUM-11]]:

```fuga clean value=0.5499999523162842
(lerp 0.7 0.1 0.25)
```

```fuga clean value=0.5499999523162842
(+ (* (- 1.0 0.25) 0.7) (* 0.25 0.1))
```

```fuga clean value=0.10000000149011612
(lerp 0.7 0.1 1.0)
```

```fuga clean value=1.0
(lerp 100000000.0 1.0 1.0)
```

Liegen `a` und `b` gleich, kann das Ergebnis knapp neben ihnen liegen:

```fuga clean value=0.09999999403953552
(lerp 0.1 0.1 0.1)
```

`lerp` nimmt drei Argumente, zwei Werte eines Typs und ein Gewicht in `Float`; sonst ist der Aufruf `E-AUFRUF-01` oder `E-TYP-09`:

```fuga finding=E-AUFRUF-01@1
(lerp 0.7 0.1)
```

```fuga finding=E-TYP-09@1
(lerp 0.7 true 0.5)
```

Über einem Raster kennt nur die Bibliothek `lerp` ([[FADE-20]]); dort hält das Modell an:

```fuga clean open=library
(lerp (generate (vox 2 1 1) (fn [p] 1.0)) (generate (vox 2 1 1) (fn [p] 0.0)) 0.5)
```

## Modell

`lerp` ist ein Operator der Bibliothek mit dem Typparameter `t`, der `Lerp` braucht ([[FADE-19]], [[IFACE-03]]).

```python
LERP = Signature('lerp', [Con('t'), Con('t'), FLOAT], {}, Con('t'), {'t': Con('t')}, [('Lerp', 't')])


def lerp(a, b, w):
    return apply_operator('+', [apply_operator('*', [apply_operator('-', [1.0, w]), a]), apply_operator('*', [w, b])])


def lerp_here(a, b, w, node, env, run):
    """lerp at the type its place has in the run: what the instance of that type computes (IFACE-28)."""
    trees = env.values[PROGRAM]
    return interpolated(type_at(node.path, 't', trees), a, b, w, node, trees, run, lerp)


@scanner('lerp')
def scan_lerp(node, scope, owner, facts):
    for item in node.items[1:]:
        scan(item, scope, owner, facts)


@typer('lerp')
def type_lerp(node, t):
    result = call_with(LERP, node, t)
    over_raster(result, node, t)
    return result


@form('lerp')
def eval_lerp(node, env, run):
    return lerp_here(*[evaluate(item, env, run) for item in node.items[1:]], node, env, run)
```
