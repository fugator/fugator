---
type: rule
id: LETTER-33
title: "Ein Wert oder eine Funktion"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-33 Ein Wert oder eine Funktion

> Hinter `:text`, `:at`, `:color` und `:pose` steht an `draw-text` ein `fn`, das je Element auf der CPU rechnet, oder ein Wert, der für jedes gilt.

Satz N33 zu W3 ([[ADR-0161]]). An `draw-strokes` steht hinter `:width` und `:color` immer ein `fn` ([[DRAW-59]]); hier zeichnet man meistens einen Text:

```pycon
>>> picture('(draw-text (layout "a" :size 2.0) :at (vec2 1.0 0.0))', 4, 2)
'4x2[0.0;0.0;1.0;1.0|0.0;0.0;1.0;1.0]'
>>> picture('(draw-text [(vec2 -0.5 0.5) (vec2 0.5 0.5)] :text (layout "a" :size 1.0) :at (fn [p] p) :color (rgba 1.0 1.0 1.0 0.5))', 4, 2)
'4x2[0.0;0.5;0.5;0.0|0.0;0.0;0.0;0.0]'
```

Ein `layout` in einem solchen `fn` bleibt nicht stehen, denn nativer Code ruft es je Element auf ([[INCR-21]]); `check` sagt es ([[INCR-31]]):

```fuga finding=W-KOSTEN-03@2 size=4x2
(draw-text ["a" "b"]
  :text (fn [s] (layout s :size 1.0))
  :at (fn [s] (vec2 (if (= s "a") -0.5 0.5) 0.5)))
```

```fuga finding=W-KOSTEN-03@4 size=4x2
(defop gross [(s String)] -> Layout (layout s :size 1.0))
(draw-text ["a" "b"]
  :at (vec2 0.0 0.0)
  :text gross)
```

Auch in einem `for-each` mit `:key` bleibt dort nichts je Element stehen ([[COLL-56]]):

```fuga finding=W-KOSTEN-03@2,W-HINWEIS-01@3 size=4x2
(draw-text ["a"]
  :text (fn [s] (layout (str (count
    (for-each [i [1 2] :key i] (count (range i))))))))
```

Steht er in einer Liste, die ein `for-each` mit `:key` gibt, setzt er nur neu, was sich ändert:

```pycon
>>> picture('''(defrecord Schild (text Layout) (at Vec2))
... (draw-text (for-each [s ["a" "b"] :key s] (Schild :text (layout s :size 1.0) :at (vec2 (if (= s "a") -0.5 0.5) 0.5))))''', 4, 2)
'4x2[0.0;1.0;1.0;0.0|0.0;0.0;0.0;0.0]'
```

Der Wert oder was das `fn` gibt, hat den Typ des Felds:

```fuga finding=E-TYP-09@1,E-TYP-09@2,E-TYP-09@3,E-TYP-09@4 size=4x2
(let [a (draw-text (layout "a") :at 1.0)
      b (draw-text (layout "a") :at (fn [e] 1.0))
      c (draw-text (layout "a") :color (vec3 1.0 1.0 1.0))
      d (draw-text (layout "a") :text "a")]
  1)
```

Es rechnet auf der CPU und darf eine Liste lesen:

```pycon
>>> SLOTS['draw-text'] == {':text': 'cpu', ':at': 'cpu', ':color': 'cpu', ':pose': 'cpu'}
True
```

```fuga finding=W-KOSTEN-03@2 size=4x2
(let [xs [0.25 0.25]]
  (draw-text (layout "a") :at (fn [e] (vec2 (fold 0.0 xs (fn [a x] (+ a x))) 0.0))))
```

## Modell

```python
SLOTS['draw-text'] = {':' + name: 'cpu' for name in READS}
NATIVE_CALLS['draw-text'], NATIVE_CALLS['text'] = (*SLOTS['draw-text'], ':order'), (':at', ':color', ':pose')


def type_slot(name, element, got, node, t):
    """Behind the keyword of a name draw-text reads stands a value of its type or a fn that gives one for the element."""
    word = ':' + name
    place = call_parts(node)[1][word]

    def check():
        if seen(got, t).name == 'Fn':
            given = READS[name] or t.var(node.line)
            t.expect(fn_type([element], given), got, place, word)
            fits_read(name, given, place, word, t)
        else:
            fits_read(name, got, place, word, t)
    t.known(got, check)
```
