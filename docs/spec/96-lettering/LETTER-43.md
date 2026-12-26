---
type: rule
id: LETTER-43
title: "Eine Zeile in der Ecke"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-43 Eine Zeile in der Ecke

> `(hud b s)` ist das Bild `b`, in das der `String` `s` in Weiß mit `:size` 0.05 gezeichnet ist, linksbündig, 0.05 vom linken und vom oberen Rand der Welt von `b`.

Satz N43 zu P8 ([[ADR-0161]]). Das Bild ist 2 hoch, 0.05 davon sind auf 1080 Zeilen 27 Pixel. Hier ist es 40 × 40 Texel groß, eines ist 0.05 breit, und das Zeichen steht im zweiten der zweiten Reihe:

```pycon
>>> zeilen = picture('(hud (generate (rel 1.0) (fn [p] (rgb 0.0 0.0 1.0))) "a")', 40, 40, 'r')[6:-1].split('|')
>>> [zeile.split(';')[:4] for zeile in zeilen[:3]]
[['0.0', '0.0', '0.0', '0.0'], ['0.0', '1.0', '0.0', '0.0'], ['0.0', '0.0', '0.0', '0.0']]
```

Das Raster ist so groß wie `b`, auch wo das nicht die Bezugsgröße ist:

```pycon
>>> picture('(hud (draw-text (layout "a" :size 2.0) :size (rel 0.5)) "")', 4, 2)
'2x1[0.5;0.5]'
```

```fuga finding=E-TYP-09@1,E-TYP-09@2,E-AUFRUF-01@3 size=4x2
(let [a (hud 5 "a")
      b (hud (text "a") 5)
      c (hud (text "a") "b" :size 0.1)]
  1)
```

## Modell

```python
fixed_call('hud', [PICTURE, STRING], PICTURE)


@form('hud')
def eval_hud(node, env, run):
    b, s = evaluate(node.items[1], env, run), tried(evaluate, node.items[2], env, run)
    if isinstance(s, NoValue):                            # LETTER-45
        return b
    line = set_text(s, {':size': single(0.05), ':align': Keyword(':left'), ':anchor': Keyword(':top')}, node)
    canvas, view = canvas_from(b, {None: 'Color'}, False, ':over', run), view_for(None)
    placed = place_of(Vector((f_sub(single(0.05), canvas.aspect), f_sub(1.0, single(0.05)))), None)
    paint(canvas, view, [boxes_part([around(line.extent)], placed, Color((0.0, 0.0, 0.0, 0.5)), view, canvas)])
    paint(canvas, view, [boxes_part([box for sign, *box in line.signs], placed, WHITE, view, canvas)])
    return finished(canvas)
```
