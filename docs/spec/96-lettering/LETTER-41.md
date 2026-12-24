---
type: rule
id: LETTER-41
title: "Setzen und zeichnen in einem Wort"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-41 Setzen und zeichnen in einem Wort

> `(text s …)` ist `(draw-text (layout s …) …)`: `:font`, `:size`, `:width`, `:align`, `:anchor`, `:line` und `:digits` gelten für `layout`, `:at`, `:color`, `:pose`, `:into`, `:blend` und `:camera` für `draw-text`.

Satz N41 zu Karte K1 ([[ADR-0161]]):

```pycon
>>> picture('(text "a" :size 1.0 :align :left :at (vec2 -2.0 0.5))', 4, 2)
'4x2[1.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0]'
>>> kurz = '(text "ab cd" :size 1.0 :width 2.0 :anchor :top :line 0.5 :digits :natural :at (vec2 0.5 1.0) :color (rgb 0.5 0.0 0.0))'
>>> lang = '(draw-text (layout "ab cd" :size 1.0 :width 2.0 :anchor :top :line 0.5 :digits :natural) :at (vec2 0.5 1.0) :color (rgb 0.5 0.0 0.0))'
>>> picture(kurz, 4, 2, 'r') == picture(lang, 4, 2, 'r'), picture(kurz, 4, 2, 'r')
(True, '4x2[0.0;0.25;0.5;0.25|0.0;0.125;0.25;0.125]')
```

Er ist ein Bild wie jedes andere und liegt mit `over` über einem ([[DRAW-30]]); mit `:into` zeichnet er hinein, auch in das Feld `color` ([[DRAW-91]]):

```pycon
>>> rot = '(generate (rel 1.0) (fn [p] (rgb 1.0 0.0 0.0)))'
>>> picture(f'(over {rot} (text "a" :size 2.0 :color (rgb 0.0 0.0 1.0)))', 4, 2, 'r')
'4x2[1.0;0.0;0.0;1.0|1.0;0.0;0.0;1.0]'
>>> picture(f'(let [rot {rot}] (text "a" :size 2.0 :into rot :blend :add))', 4, 2, 'r')
'4x2[1.0;2.0;2.0;1.0|1.0;2.0;2.0;1.0]'
```

Eine Angabe für das Ziel, `:order` und `:depth` hat er nicht (W1); `:size` ist die Schrift, und das Raster misst sich an der Bezugsgröße oder an `:into`:

```fuga finding=E-TYP-09@1 size=4x2
(text "a" :size (rel 0.5))
```

```fuga finding=E-AUFRUF-01@1,E-AUFRUF-01@2 size=4x2
(let [a (text "a" :depth true)
      b (text "a" :order (fn [e] 1))]
  1)
```

```fuga finding=E-GROESSE-02@1
(text "a" :size 0.2)
```

```fuga finding=E-TYP-09@1,E-ZEICHNEN-10@2 size=4x2
(let [a (text 5)
      b (text "a" :blend :multiply)]
  1)
```

Ein `fn` hinter `:at` läuft wie an `draw-text` je Element ([[INCR-31]]):

```fuga finding=W-KOSTEN-03@2,W-HINWEIS-01@3 size=4x2
(text "a"
  :at (fn [e] (vec2 (float (count
    (for-each [i [1 2] :key i] (count (range i))))) 0.0)))
```

Bindet ein Programm den Namen selbst, meint er das Eigene ([[LET-11]]), und ein Feld oder ein Parameter, der so heißt, zeichnet nichts:

```fuga clean value="7"
(let [text (str 7)] text)
```

```fuga clean value=Satz[1.0|7@-0.5/-0.5]
(let [text (str 7)]
  (layout text :size 1.0))
```

```fuga clean value=2
(defrecord Karte (text String) (layout Int))
(defop laenge [(text String)] -> Int (count (chars text)))
(let [k (Karte :text "ab" :layout 1)] (laenge k.text))
```

## Modell

```python
DRAWS['text'] = (':into', ':blend')
OVER_COLLECTION.append('text')
OF_THE_DRAWING = (*DRAWS['text'], ':camera', ':at', ':color', ':pose', ':opacity')      # what text takes besides the options of layout


@typer('text')
def type_text(node, t):
    parts = named_call('text', node, t, 1, (), (*SET_OPTIONS, *OF_THE_DRAWING), behind_font(node))
    if parts is None:
        return ANY
    type_set(parts, t)
    typed = {word: type_of(value, t) for word, value in parts[1].items() if word in OF_THE_DRAWING}
    expect_option(FLOAT, typed, ':opacity', node, t)
    return type_drawn(ALONE, typed, node, t)


@form('text')
def eval_text(node, env, run):
    (s,), options = call_parts(node)
    drawing = {word: evaluate(value, env, run) for word, value in options.items() if word in OF_THE_DRAWING}
    return texts_drawn(set_text(evaluate(s, env, run), set_options(options, env, run), node), drawing, node, run)
```
