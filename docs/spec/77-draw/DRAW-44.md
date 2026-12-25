---
type: rule
id: DRAW-44
title: "Felder mit einem Probepunkt"
status: decided
diagnostic: E-ZEICHNEN-03
decisions:
  - "[[ADR-0094]]"
---
# DRAW-44 Felder mit einem Probepunkt

> Ein Feld aus `Int`, `Bool` oder einem Enum hat einen einzigen Probepunkt, die Mitte des Texels, und geht nur mit `:replace`; mit einer anderen Art zu mischen ist es `E-ZEICHNEN-03`.

Satz N31, aus N24 von [[ADR-0092]] ([[ADR-0094]], P4). So schreibt man ein Raster aus Nummern für einen Treffertest (E12). Ohne `:blend` ist es `:over`:

```fuga finding=E-ZEICHNEN-03@2 size=2x2
(defrecord Lage (farbe Color) (nr Int))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :nr 7)))
```

```fuga finding=E-ZEICHNEN-03@2 size=2x2
(defrecord Treffer (da Bool))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :max :fragment (fn [f i] (Treffer :da true)))
```

Mit `:replace` hat `nr` den Wert in jedem Texel, dessen Mitte das Dreieck deckt; im Texel oben rechts deckt es 6 von 16 Probepunkten, aber nicht die Mitte, die auf seiner Diagonalen liegt:

```fuga clean size=2x2
(defrecord Lage (farbe Color) (nr Int))
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :nr 7)))]
  b.nr)
```

```pycon
>>> picture('''(defrecord Lage (farbe Color) (nr Int))
... (let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :nr 7)))]
...   b.nr)''', 2, 2)
'2x2[7;0|0;0]'
```

Steht hinter `:blend` oder hinter dem Namen, der dort steht, eine andere Art, meldet es diese Regel; was der Text nicht zeigt, ist Sache von [[LAYER-04]]:

```pycon
>>> dreieck = '(mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])'
>>> art = lambda oben, blend: [f.line for f in RULES['DRAW-44'](gather(read(f'(let [{oben}]\n  (draw {dreieck} :blend {blend} :fragment (fn [f i] 3)))')))]
>>> art('', ':max'), art('art :max', 'art'), art('', ':replace'), art('art (prev art :max)', 'art')
([2], [2], [], [])
```

Steht erst im Lauf fest, mit welcher Art `draw` mischt, ist es derselbe Fehler ([[LAYER-04]]):

```fuga finding=E-ZEICHNEN-03@3 size=2x2
(defrecord Treffer (da Bool))
(let [art (prev art :replace)]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend art :fragment (fn [f i] (Treffer :da true))))
```

## Modell

```python
@rule('DRAW-44')
def one_probe_replaces(facts):
    for node, what in with_one_probe(facts):
        if blend_shown(node, facts) not in (':replace', None):    # what the text does not show: LAYER-04
            yield Finding('E-ZEICHNEN-03', node.line, f'{what} hat einen Probepunkt und geht nur mit :blend :replace')


def with_one_probe(facts):
    """Each draw and draw-strokes that writes into fields with a single probe, with what a message calls the first."""
    t = typing(facts)
    for node, value in drawn_values(facts):
        kinds = {name: kind_of_type(typ, t) for name, typ in fields_drawn(value, t).items()}
        ones = [name for name, kind in kinds.items() if kind is not None and one_probe(kind)]
        if ones:
            yield node, "das Raster" if ones[0] is None else "das Feld " + ones[0]


def blend_shown(node, facts):
    """The way to mix as the text shows it: the keyword written, or the one a let binds to the name written; :over
    without :blend; None where the text does not show it."""
    value = call_parts(node)[1].get(':blend')
    if value is None:
        return ':over'
    e = bound_expression(value, facts) if is_name(value) else value
    return e.text if e is not None and is_keyword(e) else None
```
