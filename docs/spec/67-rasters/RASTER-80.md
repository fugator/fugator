---
type: rule
id: RASTER-80
title: ":scale liest wie sample"
status: proposed
decisions:
  - "[[ADR-0129]]"
---
# RASTER-80 `:scale` liest wie `sample`

> `:scale s` an einem `readback` liest eine Textur zurück, deren Größe die der gelesenen mal `s` ist, gerundet wie bei `(rel s)`, und deren Texel sind, was `sample` mit Filter an ihren Mitten in der gelesenen liest.

Satz N8 ([[ADR-0129]]), Karte zu [[NR-81]]. Der Satz nimmt nur, was schon gilt: die Rundung aus [[RASTER-18]], die Mitten aus [[RASTER-11]] und das Mischen aus [[RASTER-49]]. Welche Zahl gilt, wenn sie sich zwischen dem Tick des Bildes und dem seiner Ankunft ändert, ist offen ([[NR-202]]). `(readback a start :scale 0.5)` liest dasselbe zurück wie ein `generate` mit `sample`, hier bei 4 × 2:

```fuga clean value=2x1[0.5;4.5] size=4x2
(let [a (generate (rel 1.0) (fn [p] (- (* 8.0 p.uv.x) 1.5)))
      b (generate (rel 0.5) (fn [p] (sample a p.uv)))]
  b)
```

Ein Programm sieht davon nichts, solange das Modell den Typ `Image` nicht kennt ([[GPU-51]]). Was das `Image` hält, steht in der Meldung, mit der das Modell anhält. Je Texel sind es die vier nächsten, hier 0.5 aus −0.5 und 1.5 (in zwei gleichen Reihen):

```pycon
>>> run_ticks(read('(readback (generate (rel 1.0) (fn [p] (- (* 8.0 p.uv.x) 1.5))) 0.0 :scale 0.5)'), 2, size=(4, 2))
Traceback (most recent call last):
    ...
NotModelled: library: readback in Zeile 1 gibt ein Image aus 2x1[0.5;4.5]
```

Bei einem Viertel mischt jeder Texel vier von sechzehn, nicht den Mittelwert aller; von den acht Spalten `0.0` bis `7.0` liest er die beiden um seine Mitte:

```pycon
>>> run_ticks(read('(readback (generate (rel 1.0) (fn [p] (- (* 8.0 p.uv.x) 0.5))) 0.0 :scale 0.25)'), 2, size=(8, 4))
Traceback (most recent call last):
    ...
NotModelled: library: readback in Zeile 1 gibt ein Image aus 2x1[1.5;5.5]
```

Jede Zahl geht, und mindestens ein Texel bleibt je Richtung. Ohne `:scale` kommt die Textur, wie sie ist:

```pycon
>>> run_ticks(read('(readback (generate (rel 1.0) (fn [p] p.uv.x)) 0.0 :scale 0.01)'), 2, size=(4, 1))
Traceback (most recent call last):
    ...
NotModelled: library: readback in Zeile 1 gibt ein Image aus 1x1[0.5]
>>> run_ticks(read('(readback (generate (rel 1.0) (fn [p] 0.5)) 0.0 :scale 2.0)'), 2, size=(1, 1))
Traceback (most recent call last):
    ...
NotModelled: library: readback in Zeile 1 gibt ein Image aus 2x2[0.5;0.5|0.5;0.5]
>>> run_ticks(read('(readback (generate (rel 1.0) (fn [p] p.uv.x)) 0.0)'), 2, size=(2, 1))
Traceback (most recent call last):
    ...
NotModelled: library: readback in Zeile 1 gibt ein Image aus 2x1[0.25;0.75]
```

Ein Wert mit null Dimensionen, ein Pool und ein `Int` hinter `:scale` passen nicht; das sagen die Typen der Raster, und das Modell hält an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :scale 0.5)
```

```fuga finding=W-HINWEIS-11@1 open=raster-signatures
(readback (pool Float :capacity 2) [] :scale 0.5)
```

Der Prüfer sieht es, auch wo der Lauf nicht hinkommt:

```fuga clean open=raster-signatures size=2x1
(if false (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :scale 0.5) 0.0)
```

```fuga open=raster-signatures size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))
      f (fn [] (mean a :else 0.0))]
  (readback (f) 0.0 :scale 0.5))
```

```pycon
>>> run_ticks(read('(readback (generate (rel 1.0) (fn [p] p.uv.x)) 0.0 :scale 1)'), 2, size=(2, 1))
Traceback (most recent call last):
    ...
NotModelled: raster-signatures: :scale in Zeile 1: die Zahl oder das Texel ist kein Float
>>> run_ticks(read('(readback (generate (rel 1.0) (fn [p] p.px.x)) 0 :scale 0.5)'), 2, size=(2, 1))
Traceback (most recent call last):
    ...
NotModelled: raster-signatures: :scale in Zeile 1: die Zahl oder das Texel ist kein Float
```

Zeigt der Text die Textur, fragt der Prüfer nichts:

```pycon
>>> facts = gather(read('(readback (generate (rel 1.0) (fn [p] 1.0)) 0.0 :scale 0.5)'))
>>> list(RULES['RASTER-80'](facts)), [u for u in facts.undetermined if 'raster-signatures' in u]
([], [])
```

## Modell

```python
def read_at_scale(r, k, node):
    """The texture that :scale k reads back: each side times k, rounded like (rel k), and at the middle of each texel
    what sample with a filter reads."""
    if not isinstance(k, float) or not isinstance(r.texels[0], float):
        not_modelled('raster-signatures', f':scale in Zeile {node.line}: die Zahl oder das Texel ist kein Float')
    size = scaled_size(r.size, k)
    return Raster(size, tuple(sampled(r, [middle(i, n) for i, n in zip(px, size)], ':clamp') for px in positions(size)))


SMALLER.append(read_at_scale)


@rule('RASTER-80')
def scale_of_a_texture(facts):
    """:scale at a value the text shows to be no texture: the model stops."""
    for node in facts.notes.get('scaled', []):
        if shown(node.items[1], facts) not in (2, None):
            leave_open(facts, 'raster-signatures', f'readback in Zeile {node.line} mit :scale liest keine Textur')
    yield from ()
```
