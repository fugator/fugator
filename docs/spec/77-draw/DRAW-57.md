---
type: rule
id: DRAW-57
title: "Ohne Feld und Slot"
status: decided
diagnostic: E-ZEICHNEN-05
decisions:
  - "[[ADR-0094]]"
---
# DRAW-57 Ohne Feld und Slot

> Fehlen `curve`, `width` oder `color` und sein Slot, bei `width` und `color` auch das Feld gleichen Namens am Eckpunkt der Kurve, ist es `E-ZEICHNEN-05` am Aufruf.

Satz N39b, aus N30 von [[ADR-0092]] ([[ADR-0094]], Karte K4). Das Beispiel der Karte: `Spur` ohne `width` ist `E-ZEICHNEN-05` in der Zeile des Aufrufs; mit `:width (fn [s] 1.0)` zeichnet es wie das erste Beispiel von [[DRAW-55]]:

```fuga finding=E-ZEICHNEN-05@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (color Color))
(draw-strokes [(Spur :curve (curve (list Vec2)) :color (rgb 1.0 1.0 1.0))])
```

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :color (rgb 1.0 1.0 1.0))] :width (fn [s] 1.0))''', 8, 2)
'8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.9375;1.0;1.0;1.0;1.0;1.0;1.0;0.9375]'
```

Hat der Eckpunkt der Kurve das Feld, fehlt nichts ([[DRAW-14]]). Ein Element, das kein Record ist, hat keine Felder:

```fuga clean size=2x2
(defrecord Breit (pos Vec2) (width Float))
(defrecord Spur (curve (Curve Breit)) (color Color))
(draw-strokes [(Spur :curve (curve (list Breit)) :color (rgb 1.0 1.0 1.0))])
```

```fuga finding=E-ZEICHNEN-05@1 size=2x2
(draw-strokes [(curve (list Vec2))] :width (fn [s] 1.0) :color (fn [s] (rgb 1.0 1.0 1.0)))
```

```fuga clean size=2x2
(draw-strokes [(curve (list Vec2))] :curve (fn [s] s) :width (fn [s] 1.0) :color (fn [s] (rgb 1.0 1.0 1.0)))
```

## Modell

Fehlen mehrere, ist es ein Befund am Aufruf, der sie alle nennt. Wo der Prüfer den Typ des Elements oder des Eckpunkts nicht kennt, meldet er nichts.

```python
@rule('DRAW-57')
def stroke_without_field(facts):
    t = typing(facts)
    for node, element, vertex in facts.notes.get('strokes', []):
        slots = call_parts(node)[1]
        missing = [name for name in ('curve', 'width', 'color') if ':' + name not in slots
                   and has_field(element, name, t) is False and (name == 'curve' or has_field(vertex, name, t) is False)]
        if missing:
            yield Finding('E-ZEICHNEN-05', node.line, f'draw-strokes liest {", ".join(missing)}: weder ein Slot noch ein Feld dieses Namens')


def has_field(typ, name, t):
    """Has a value of this type this field? None where the checker does not know the type."""
    whole = seen(typ, t)
    if is_record(whole, t):
        return name in t.facts.notes['fields'][whole.name]
    return None if whole == ANY or isinstance(whole, Var) else False
```
