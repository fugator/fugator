---
type: rule
id: LETTER-40
title: "Ein Element ohne Text"
status: decided
decisions:
  - "[[ADR-0161]]"
diagnostic: E-ZEICHNEN-05
---
# LETTER-40 Ein Element ohne Text

> Hat ein Element kein Feld `text` und der Aufruf kein `:text`, ist es `E-ZEICHNEN-05` am Aufruf.

Satz N40 zu Karte K1 ([[ADR-0161]]), wie bei `draw-strokes` ([[DRAW-57]]). Ein `Layout` in einer Liste ist ein Element wie jedes andere:

```fuga finding=E-ZEICHNEN-05@1,E-ZEICHNEN-05@2 size=4x2
(let [a (draw-text ["a" "b"])
      b (draw-text [(layout "a") (layout "b")])]
  1)
```

```fuga finding=E-ZEICHNEN-05@2 size=4x2
(defrecord Punkt (at Vec2))
(draw-text (list Punkt))
```

Hinter `:text` genügt ein Satz für alle:

```fuga clean value=1 size=4x2
(let [b (draw-text ["a" "b"] :text (layout "a"))]
  1)
```

## Modell

```python
@rule('LETTER-40')
def element_without_text(facts):
    t = typing(facts)
    for node, element in facts.notes.get('lettered', []):
        whole = seen(element, t)
        if ':text' not in call_parts(node)[1] and known_type(whole) and 'text' not in (fields_in(whole, t) or {}):
            yield Finding('E-ZEICHNEN-05', node.line, f'draw-text braucht einen Text: weder ein :text noch ein Feld text an {show_type(whole)}')
```
