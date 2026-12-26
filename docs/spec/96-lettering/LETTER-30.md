---
type: rule
id: LETTER-30
title: "Gesetzte Texte zeichnen"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-30 Gesetzte Texte zeichnen

> `draw-text` zeichnet je Element einer Sammlung einen gesetzten Text, mit `:size`, `:into`, `:blend`, `:order`, `:camera` und `:depth` wie `draw`.

Satz N30 zu Karte K1 ([[ADR-0161]]): `draw-text` hat dieselben Angaben für Ziel, Mischen, Reihenfolge und Kamera wie `draw-strokes` ([[DRAW-54]]). An ihm heißt `:size` die Größe des Rasters, an `layout` die der Schrift (W1). Zwei Texte übereinander in einem Bild mit 2 × 1 Texeln:

```pycon
>>> picture('(draw-text [(layout "a" :size 1.0) (layout "b" :size 1.0)] :text (fn [l] l) :size (rel 0.5))', 4, 2)
'2x1[0.125;0.125]'
```

Mit `:into` zeichnet er in ein anderes Bild, mit `:order` und `:blend` wie `draw`:

```pycon
>>> rot = '(generate (rel 1.0) (fn [p] (rgb 1.0 0.0 0.0)))'
>>> picture(f'(let [rot {rot}] (draw-text (layout "a" :size 2.0) :into rot))', 4, 2, 'g')
'4x2[0.0;1.0;1.0;0.0|0.0;1.0;1.0;0.0]'
>>> picture(f'(let [rot {rot}] (draw-text (layout "a" :size 2.0) :into rot :blend :replace :color (rgb 0.0 0.0 1.0)))', 4, 2, 'r')
'4x2[1.0;0.0;0.0;1.0|1.0;0.0;0.0;1.0]'
>>> farbig = '''(defrecord Wort (text Layout) (color Color) (n Int))
... (draw-text [(Wort :text (layout "a" :size 2.0) :color (rgb 1.0 0.0 0.0) :n 2) (Wort :text (layout "b" :size 2.0) :color (rgb 0.0 0.0 0.0) :n 1)]'''
>>> picture(farbig + ')', 4, 2, 'r'), picture(farbig + ' :order (fn [w] w.n))', 4, 2, 'r')
('4x2[0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0]', '4x2[0.0;1.0;1.0;0.0|0.0;1.0;1.0;0.0]')
```

Mit `:depth true` trägt das Ergebnis ein Feld `depth` ([[DRAW-48]]), und der nähere Text steht vorn, auch wenn er zuerst kommt. Ein Text in der Ebene z = 1 ist 7 von der Kamera entfernt, die ohne Angabe gilt ([[CAM-08]]):

```pycon
>>> tief = '''(let [a (layout "a" :size 2.0)
...       bild (draw-text [(vec3 0.0 0.0 1.0) (vec3 0.0 0.0 0.0)] :depth true :text a :at (fn [p] p) :color (fn [p] (rgb p.z 0.0 0.0)))]'''
>>> picture(tief + ' bild.color)', 4, 2, 'r'), picture(tief + ' bild.depth)', 4, 2)
('4x2[0.25;1.0;1.0;0.25|0.25;1.0;1.0;0.25]', '4x2[7.0;7.0;7.0;7.0|7.0;7.0;7.0;7.0]')
```

Was an `draw` an Ziel und Mischen ein Fehler ist, ist es hier auch:

```fuga finding=E-ZEICHNEN-02@1 size=4x2
(let [b (text "a")] (draw-text (layout "a") :size (rel 0.5) :into b))
```

```fuga finding=E-GROESSE-02@1
(draw-text (layout "a"))
```

```fuga finding=E-ZEICHNEN-07@2 size=4x2
(let [b (text "a")]
  (draw-text (layout "a") :into b :depth true))
```

Hinter `:depth` steht im Text `true` oder `false`, wie an `draw` ([[LAYER-03]]):

```fuga finding=E-ZEICHNEN-07@2 size=4x2
(let [d true]
  (draw-text (layout "a") :size (rel 0.5) :depth d))
```

```fuga finding=E-ZEICHNEN-09@1 size=4x2
(draw-text (layout "a") :size (vox 2 2 2))
```

```fuga finding=E-ZEICHNEN-10@1 size=4x2
(draw-text (layout "a") :blend :multiply)
```

```fuga finding=E-ZEICHNEN-08@2 size=4x2
(let [b (generate (rel 1.0) (fn [p] 1.0))]
  (draw-text (layout "a") :into b))
```

`:fragment` hat er nicht (W1), und was keine Sammlung ist, zeichnet er nicht:

```fuga finding=E-AUFRUF-01@1 size=4x2
(draw-text (layout "a") :fragment (fn [f e] (rgb 1.0 1.0 1.0)))
```

```fuga finding=E-TYP-07@1 size=4x2
(draw-text 5)
```

## Modell

```python
DRAWS['draw-text'] = DRAWS['draw']
OVER_COLLECTION.append('draw-text')


@typer('draw-text')
def type_draw_text(node, t):
    parts = named_call('draw-text', node, t, 1, (), (*DRAWS['draw-text'], ':order', ':camera', ':text', ':at', ':color', ':pose'))
    if parts is None:
        return ANY
    (xs,), options = parts
    typed = {word: type_of(value, t) for word, value in options.items()}
    return type_drawn(type_of_each(type_of(xs, t), xs, t), typed, node, t)


def type_drawn(element, typed, node, t):
    """The type of what draw-text and text give; element: the type of what they draw one by one."""
    type_options(typed, element, node, t)
    type_reads(element, typed, node, t)
    t.facts.note('lettered', (node, element))
    t.facts.note('stroked', (node, COLOR))
    return target_type(typed, COLOR, node, t)


@form('draw-text')
def eval_draw_text(node, env, run):
    return texts_drawn(evaluate(argument(node, 0), env, run), draw_options(node, env, run), node, run)


def texts_drawn(xs, options, node, run):
    canvas = target_of(options, node, run)
    view = view_for(options.get(':camera'))
    if view is not None:
        for x in instances_in_order(each_text(xs, node), options, run, node):
            paint(canvas, view, [text_part(x, options, view, canvas, run, node)])
    return finished(canvas)
```
