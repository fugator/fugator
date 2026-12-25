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

Über Rastern mischt `lerp` Texel für Texel ([[IFACE-36]]):

```fuga clean value=2x1x1[0.5;0.5]
(lerp (generate (vox 2 1 1) (fn [p] 1.0)) (generate (vox 2 1 1) (fn [p] 0.0)) 0.5)
```

Schreibt das Programm eine Instanz für das Raster selbst, geht sie vor ([[RASTER-32]]), auch am `xfade`:

```fuga clean value=2x1[1.0;1.0] size=2x1
(instance Lerp (Texture Float) (lerp [a b w] (if (< w 0.5) a b)))
(lerp (fill (rel 1.0) 0.0) (fill (rel 1.0) 1.0) 0.75)
```

```fuga clean value=2x1[0.0;0.0],2x1[0.0;0.0],2x1[1.0;1.0] ticks=3 size=2x1
(instance Lerp (Texture Float) (lerp [a b w] (if (< w 0.5) a b)))
(defenum Seite (Links) (Rechts))
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (Links) (Rechts))]
  (xfade s :time 0.05
    ((Links) (fill (rel 1.0) 0.0))
    ((Rechts) (fill (rel 1.0) 1.0))))
```

Die Instanz bekommt die ganzen Raster und rechnet einmal, nicht je Texel. Hier gibt sie selbst ein Raster, das Gewicht mal `p.uv.x`:

```fuga clean value=2x1[5.0;5.0],2x1[0.0625;0.1875],2x1[0.125;0.375] ticks=3 size=2x1
(instance Lerp (Texture Float) (lerp [a b w] (generate (rel 1.0) (fn [p] (* w p.uv.x)))))
(defenum Seite (Links) (Rechts))
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (Links) (Rechts))]
  (xfade s :time 0.06666667
    ((Links) (fill (rel 1.0) 5.0))
    ((Rechts) (fill (rel 1.0) 7.0))))
```

Verschieden groß dürfen die Raster dann sein, wie an jedem Aufruf einer Methode mit einer Instanz für das Raster; `E-GROESSE-01` steht nur, wo Texel für Texel gerechnet wird ([[RASTER-22]]):

```fuga clean value=1x1[5.0]
(instance Lerp (Texture Float) (lerp [a b w] a))
(defenum Seite (Links) (Rechts))
(xfade (Links)
  ((Links) (fill (pixels 1 1) 5.0))
  ((Rechts) (fill (pixels 2 1) 7.0)))
```

Eine Instanz für ein Raster mit anderen Texeln ändert daran nichts; diese hier mischt `xfade` Texel für Texel:

```fuga finding=E-GROESSE-01@3 size=2x1
(instance Lerp (Texture Int) (lerp [a b w] a))
(defenum S (L) (R))
(xfade (L) ((L) (fill (rel 1.0) 1.0)) ((R) (fill (rel 0.5) 2.0)))
```

## Modell

`lerp` ist ein Operator der Bibliothek mit dem Typparameter `t`, der `Lerp` braucht ([[FADE-19]], [[IFACE-03]]).

```python
LERP = Signature('lerp', [Con('t'), Con('t'), FLOAT], {}, Con('t'), {'t': Con('t')}, [('Lerp', 't')])


def lerp(a, b, w):
    return apply_operator('+', [apply_operator('*', [apply_operator('-', [1.0, w]), a]), apply_operator('*', [w, b])])


MIX[0] = lerp
MIXING.append('lerp')


MIXED = [lambda node, typ, values, run, compute: compute()]     # what a mix as a whole computes with (the report of chapter 71)


def mixed(values, compute, node, env, run, what):
    """compute(type, values) at the type this place has in the run (IFACE-28); over a raster for which the program
    writes no instance texel by texel, with the type of a texel (FADE-52)."""
    trees = env.values[PROGRAM]
    typ = type_at(node.path, 't', trees)
    if shape(typ) and ('Lerp', show_type(typ)) in instances_in(trees)[1]:
        return MIXED[0](node, typ, values, run, lambda: compute(typ, values))
    texel = typ.args[0] if shape(typ) else typ
    return MIXED[0](node, texel, values, run, lambda: OVER_TEXELS[0](values, lambda values: compute(texel, values), what, node, run))


@scanner('lerp')
def scan_lerp(node, scope, owner, facts):
    for item in node.items[1:]:
        scan(item, scope, owner, facts)


@typer('lerp')
def type_lerp(node, t):
    return call_method(LERP, node, t)


@form('lerp')
def eval_lerp(node, env, run):
    values = [evaluate(item, env, run) for item in node.items[1:]]
    return mixed(values, lambda typ, values: interpolated(typ, *values, node, env, run), node, env, run, 'lerp')
```
