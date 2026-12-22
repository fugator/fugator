---
type: chapter
title: "Bibliothek, Teil 2: Rechnen und Farbe"
status: draft
date: 2026-12-22
needs:
  - "[[71-incremental]]"
  - "[[73-library]]"
  - "[[75-identity]]"
  - "[[76-camera]]"
  - "[[77-draw]]"
---
# Bibliothek, Teil 2: Rechnen und Farbe

Das Kapitel bringt die Regeln des Pakets „Rechnen und Farbe“, des ersten Teils von Bibliothek Teil 2 ([[ADR-0107]]): `pi` und `tau`, die Winkelfunktionen, `exp`, `log` und `pow`, `unit-circle`, `angle-of`, `rotate`, `limit-length` und `not=`, die Kanten `smoothstep` und `step`, das Rauschen `noise2`, `noise3` und `fbm` und die Farboperatoren `fade`, `shift-hue`, `luma`, `gradient-map` und `paper-grain`. Jeder Name, den kein Satz nennt, gehört weiter der Bibliothek, und an ihm hält das Modell an (Kasten `library` in [[20-expressions]]).

Ein Name dieses Kapitels ist ein Name wie die aus [[73-library]]: Bindet ein `let` oder ein Parameter ihn, ist der Aufruf der Aufruf ihres Werts ([[LET-08]]); nimmt er eine andere Zahl von Argumenten, als seine Regel sagt, ist es `E-AUFRUF-01` ([[DEFOP-34]]), und die Zahl prüft der Prüfer vor den Typen. Über einem Raster hält das Modell an diesen Namen an, wie an denen aus [[73-library]] (`library_types`): Dass sie dort Texel für Texel rechnen, sagen [[RASTER-30]] und [[RASTER-31]] (Z6 in [[ADR-0107]]), aber das Modell liftet nur Operatoren aus [[20-expressions]] und eigene ([[67-rasters]]). `paper-grain` nimmt selbst ein Raster ([[MATH-49]]).

```fuga clean open=library size=2x1
(smoothstep 0.0 1.0 (generate (rel 1.0) (fn [p] p.uv.x)))
```

Die Funktionen `sin` bis `pow`, `unit-circle` und `rotate` sagen, welche Funktion es ist, nicht, auf welches Bit sie rundet; das fragt [[NR-77]], und dort hält das Modell an, nachdem es die Typen geprüft hat, wie [[CAM-06]] an `tan` (W1 in [[ADR-0107]]). Wo eine Funktion an einer endlichen Stelle keinen reellen Wert hat, sagt ein Satz, was herauskommt ([[MATH-16]] bis [[MATH-19]], [[MATH-22]]). NaN und Unendlich rechnet das Modell nicht (Kasten `non-finite` in [[20-expressions]]). Alles andere in diesem Kapitel sind Grundrechenarten nach [[NUM-11]] und `hash` ([[RAND-06]]), jede Rechnung einzeln gerundet, und auf das Bit bestimmt.

Den Typ eines Werts auf der GPU und den von `p` im Delegate von `generate` kennt der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]) auch an diesen Namen nicht. Kommt dort beim Rechnen etwas an, das nicht den Typ hat, den der Name nimmt, hält das Modell an:

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (noise2 p)))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (noise2 p.px)))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (noise3 p)))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (fbm p)))
```

```fuga clean open=raster-signatures
(fbm (vec2 0.3 0.7) :octaves (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (angle-of p)))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (log p)))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (pow p 2.0)))
```

```fuga clean open=raster-signatures
(pow 2.0 (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (luma p)))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (shift-hue p 0.5)))
```

```fuga clean open=raster-signatures
(shift-hue (rgb 1.0 0.0 0.0) (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (limit-length (vec2 0.3 0.4) p)))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (let [v (limit-length p.px 2.0)] v.x)))
```

```fuga clean open=raster-signatures
(gradient-map 0.5 (rgb 0.0 0.0 0.0) (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

```python
library_calls('sin', 'cos', 'tan', 'asin', 'acos', 'atan', 'atan2', 'exp', 'log', 'pow', 'unit-circle', 'angle-of',
              'rotate', 'limit-length', 'not=', 'smoothstep', 'step', 'noise2', 'noise3', 'fbm', 'fade', 'shift-hue',
              'luma', 'gradient-map', 'paper-grain')


def typed_call(head, node, t, wanted, result):
    """A call whose arguments have the types wanted, in their order, and that gives result; where a Float is wanted, a
    literal without a point is one (NUM-08). Any type where library_types gives none."""
    args = library_types(head, node, t, len(wanted), len(wanted))
    for a, w in zip(args or (), wanted):
        if w == FLOAT:
            float_in(a, t, node, head)
        else:
            t.expect(w, a, node.line, head)
    return ANY if args is None else result


def fixed_name(head, wanted, result):
    """A name of this chapter that takes arguments of the types wanted, in their order, and gives result."""
    WANTED[head] = wanted                                                       # where the checker does not know one (arrived)
    TYPERS[head] = lambda node, t: typed_call(head, node, t, wanted, result)


def named_types(head, node, t, positional, optional):
    """The types of the positional arguments and of the options of a call with named parameters (named_call in
    76-camera): None after E-AUFRUF-01, where one has any type and over a raster, where the model stops (any_of)."""
    parts = named_call(head, node, t, positional, (), optional)
    if parts is None:
        return None
    args = [type_of(a, t) for a in parts[0]]
    options = {word: type_of(value, t) for word, value in parts[1].items()}
    return None if any_of(head, args + list(options.values()), node, t) else (args, options)


def named_values(node, env, run):
    """The values of the positional arguments and of the options of such a call, by keyword."""
    args, options = call_parts(node)
    return arrived(node.items[0].text, node, [evaluate(a, env, run) for a in args]), {word: evaluate(value, env, run) for word, value in options.items()}


def f_plus(a, b):
    return BASE['+'](a, b)


def f_minus(a, b):
    return BASE['-'](a, b)


def f_times(a, b):
    return BASE['*'](a, b)


def f_over(a, b):
    return BASE['/'](a, b)


def f_clamp(x, lo, hi):
    """(clamp x lo hi) with three Floats (LIB-16)."""
    return SCALAR['min'](SCALAR['max'](x, lo), hi)


def bits_open(head, node, *args):
    """Which bit the function gives, NR-77 asks, and it is open: the model stops (W1)."""
    open_question('NR-77', f'{head} in Zeile {node.line} mit ' + ' und '.join(show_value(a) for a in args))


def no_real_number(head, node, what):
    """NaN or infinity, which the model does not compute (box non-finite)."""
    not_modelled('non-finite', f'{head} in Zeile {node.line} ergibt {what}')
```

## Namen und Eigenschaften

![[MATH-01]]

![[MATH-02]]

![[MATH-03]]

![[MATH-04]]

![[MATH-05]]

![[MATH-06]]

## Zahlen und Winkel

![[MATH-07]]

![[MATH-08]]

![[MATH-09]]

![[MATH-10]]

![[MATH-11]]

![[MATH-12]]

![[MATH-13]]

![[MATH-14]]

![[MATH-15]]

## Stellen ohne reellen Wert

![[MATH-16]]

![[MATH-17]]

![[MATH-18]]

![[MATH-19]]

## Vektoren

![[MATH-20]]

![[MATH-21]]

![[MATH-22]]

![[MATH-23]]

![[MATH-24]]

![[MATH-25]]

![[MATH-26]]

## Kanten

![[MATH-27]]

![[MATH-28]]

![[MATH-29]]

## Rauschen

`noise2`, `noise3` und `fbm` rechnen aus `hash` ([[RAND-06]]) und Grundrechenarten ([[NUM-11]]); ohne [[NR-77]] ist jedes Bit bestimmt. Was `noise_at` Schritt für Schritt rechnet, sagt je ein Satz: die Ecken [[MATH-32]], ihre Richtung [[MATH-33]], ihr Wert [[MATH-34]], das Mischen [[MATH-35]], das Teilen [[MATH-36]] und das Begrenzen [[MATH-37]].

```python
def noise_at(p, seed):
    """noise2 over a Vec2, noise3 over a Vec3, with this seed (MATH-30 to MATH-37)."""
    lows, around = corners(p)
    f = [SCALAR['fract'](c) for c in components(p)]
    values = {k: corner_value(e, lows, f, seed) for k, e in around.items()}
    return bounded_noise(shrunk(mixed_corners(values, f), len(f)))
```

![[MATH-30]]

![[MATH-31]]

![[MATH-32]]

![[MATH-33]]

![[MATH-34]]

![[MATH-35]]

![[MATH-36]]

![[MATH-37]]

![[MATH-38]]

![[MATH-39]]

## Farbe

Eine Farbe ist eine `Color` mit ihren gespeicherten Kanälen r, g, b und a, linear und vormultipliziert ([[RASTER-53]], [[LIB-42]]); die Operatoren rechnen auf diesen Kanälen.

![[MATH-40]]

![[MATH-41]]

![[MATH-42]]

![[MATH-43]]

![[MATH-44]]

![[MATH-45]]

![[MATH-46]]

![[MATH-47]]

![[MATH-48]]

![[MATH-49]]

![[MATH-50]]

![[MATH-51]]
