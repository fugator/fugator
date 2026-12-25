---
type: rule
id: LETTER-31
title: "Was draw-text von einem Element liest"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-31 Was draw-text von einem Element liest

> `draw-text` liest von einem Element `text`, ein `Layout`, und, wenn es sie gibt, `at`, eine `Vec2` oder `Vec3`, `color`, eine `Color`, und `pose`, eine `Pose`; ohne `at` ist es der Nullpunkt, ohne `color` Weiß.

Satz N31 zu Karte K1 ([[ADR-0161]]), wie `draw-strokes` ([[DRAW-55]], [[DRAW-56]]):

```pycon
>>> picture('''(defrecord Schild (text Layout) (at Vec2))
... (draw-text [(Schild :text (layout "a" :size 1.0) :at (vec2 -0.5 0.5)) (Schild :text (layout "b" :size 1.0) :at (vec2 0.5 -0.5))])''', 4, 2)
'4x2[0.0;1.0;0.0;0.0|0.0;0.0;1.0;0.0]'
>>> wort = '''(defrecord Wort (text Layout) (color Color) (pose Pose))
... (draw-text [(Wort :text (layout "a" :size 1.0) :color (rgba 1.0 1.0 1.0 0.5) :pose (pose :pos (vec3 0.5 0.5 0.0)))])'''
>>> picture(wort, 4, 2), picture(wort, 4, 2, 'r')
('4x2[0.0;0.0;0.5;0.0|0.0;0.0;0.0;0.0]', '4x2[0.0;0.0;0.5;0.0|0.0;0.0;0.0;0.0]')
```

Ein Feld dieses Namens mit einem anderen Typ ist ein Fehler; andere Felder liest er nicht:

```fuga finding=E-TYP-09@5,E-TYP-09@6,E-TYP-09@7,E-TYP-09@8 size=4x2
(defrecord A (text String))
(defrecord B (text Layout) (at Float))
(defrecord C (text Layout) (color Vec3))
(defrecord D (text Layout) (pose Vec3))
(let [a (draw-text (list A))
      b (draw-text (list B))
      c (draw-text (list C))
      d (draw-text (list D))]
  1)
```

```fuga clean size=4x2
(defrecord Karte (text Layout) (at Vec3) (size Bool) (n (List Int)))
(draw-text (list Karte))
```

## Modell

```python
READS = {'text': LAYOUT, 'at': None, 'color': COLOR, 'pose': POSE}      # what draw-text reads of an element, with its type; None is a place


def type_reads(element, typed, node, t):
    for name in READS:
        if ':' + name in typed:
            type_slot(name, element, typed[':' + name], node, t)

    def check():
        fields = fields_in(seen(element, t), t) or {}
        for name in READS:
            if ':' + name not in typed and name in fields:
                fits_read(name, fields[name], node, f'das Feld {name} des Elements von {node.items[0].text}', t)
    t.known(element, check)


def fits_read(name, got, node, text, t):
    """What is read under this name has its type; a place is a Vec2 or a Vec3."""
    if READS[name] is not None:
        t.expect(READS[name], got, node, text)
        return

    def check():
        if seen(got, t) not in (VEC2, VEC3, ANY):
            t.report('E-TYP-09', t.origin(node).line, f'{text} ist eine Vec2 oder eine Vec3, nicht {show_type(seen(got, t))}')
    t.known(got, check)


def read_of(x, name, options, run, node, otherwise=None):
    """What draw-text reads of an element under this name: from the slot of that name (LETTER-33), else from the field."""
    word = ':' + name
    value = field_at(x, name) if word not in options else options[word]
    value = call(value, [x], run, node) if callable(value) else value
    return otherwise if value is None else value
```
