---
type: rule
id: ANIM-16
title: "`fit-anim`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-16 `fit-anim`

> `(fit-anim xs :tolerance e)` ergibt eine Animation, deren Anker Schlüssel von `xs` sind, der erste und der letzte eingeschlossen.

Satz N37 ([[ADR-0105]], F8), wie `fit-curve` ([[DRAW-73]]). Aus vielen Schlüsseln, einer je Tick, macht es wenige: Die Anker sind aufgenommene Schlüssel, die Griffe kommen aus den Steigungen ([[ANIM-19]], [[ANIM-20]]), und wo ein Schlüssel weiter als `e` vom Stück liegt, teilt er ([[ANIM-21]]). (0 s, 0), (1 s, 1), (2 s, 0), (3 s, 0) mit `e` = 0.1 geben Anker bei 0, 1, 2 und 3 s, mit den Werten der Schlüssel:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> fit = lambda keys, e: run_ticks(read(wert + f'(fit-anim (list {keys}) :tolerance {e})'), 1, ())[0][0]
>>> vs = lambda a: [dict(k.fields)['v'] for k in a.keys]
>>> a = fit('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 1.0) (Wert :t (seconds 2) :v 0.0) (Wert :t (seconds 3) :v 0.0)', 0.1)
>>> [in_seconds(dict(k.fields)['t']) for k in a.keys[::3]], vs(a)[::3]
([0.0, 1.0, 2.0, 3.0], [0.0, 1.0, 0.0, 0.0])
```

`:tolerance` ist Pflicht und ein `Float`; die Liste hält Schlüssel ([[ANIM-04]]):

```fuga finding=E-AUFRUF-01@2
(defrecord Wert (t Duration) (v Float))
(fit-anim (list Wert))
```

```fuga finding=E-TYP-09@2
(defrecord Wert (t Duration) (v Float))
(fit-anim (list Wert) :tolerance true)
```

```fuga finding=E-ANIMATION-01@1
(fit-anim (list 1.0 2.0) :tolerance 0.1)
```

Einen Wert auf der GPU als `:tolerance` sieht der Prüfer nicht; das Modell hält an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures
(defrecord Wert (t Duration) (v Float))
(fit-anim (list (Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 1.0))
          :tolerance (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

```fuga clean
(defrecord Wert (t Duration) (v Float))
(fit-anim (list (Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 1.0)) :tolerance 0.1)
```

## Modell

```python
library_calls('fit-anim')


@typer('fit-anim')
def type_fit_anim(node, t):
    parts = named_call('fit-anim', node, t, 1, (':tolerance',), ())
    if parts is None:
        return ANY
    (xs,), options = parts
    key = t.var(node.line)
    t.expect(list_type(key), type_of(xs, t), xs, 'fit-anim')
    animated_key(key, node, t)
    t.expect(FLOAT, type_of(options[':tolerance'], t), options[':tolerance'], ':tolerance von fit-anim')
    return Con(ANIM, (key,))


@form('fit-anim')
def eval_fit_anim(node, env, run):
    (xs,), options = call_parts(node)
    e = arrived(evaluate(options[':tolerance'], env, run), FLOAT, node)
    return Anim(tuple(fitted_keys(elements(evaluate(xs, env, run), node), e)))


def fitted_keys(xs, e):
    """The keys of the animation: those counted (ANIM-17); none or one left (ANIM-18); else the first, then for each
    piece its two handles and its last anchor (ANIM-19 to ANIM-23)."""
    kept = counted_keys(xs)
    if len(kept) < 2:
        return kept
    out = [kept[0]]
    fit_anim_section(kept, [slope_at(kept, k) for k in range(len(kept))], 0, len(kept) - 1, e, out)
    return out
```
