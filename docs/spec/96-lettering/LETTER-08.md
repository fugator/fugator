---
type: rule
id: LETTER-08
title: "Einen Text setzen"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-08 Einen Text setzen

> `(layout s …)` setzt den `String` `s`: Das Ergebnis, vom Typ `Layout`, sind seine Zeichen mit ihrer Lage, ein unveränderlicher Wert wechselnder Größe.

Satz N8 zu Karte K1 ([[ADR-0161]]). Das Modell zeigt von einem gesetzten Text seine Größe und je Zeichen, das man sieht, wo die linke untere Ecke seines Felds liegt, x und y vom Nullpunkt des Textes aus, von oben nach unten und von links nach rechts:

```fuga clean value=Satz[1.0|a@-1.0/-0.5|b@0.0/-0.5]
(layout "ab" :size 1.0)
```

Gesetzt wird nur Text ([[TEXT-06]]):

```fuga finding=E-TYP-09@1
(layout 5)
```

```fuga clean value=Satz[1.0|5@-0.5/-0.5]
(layout (str 5) :size 1.0)
```

```fuga finding=E-TYP-09@1,E-TYP-09@2,E-TYP-09@3
(let [a (layout "a" :size true)
      b (layout "a" :width "2")
      c (layout "a" :line (vec2 1.0 1.0))]
  1)
```

```fuga finding=E-AUFRUF-01@1,E-AUFRUF-01@2,E-AUFRUF-01@3
(let [a (layout)
      b (layout "a" :font)
      c (layout "a" "b" :size 1.0)]
  1)
```

```fuga finding=E-AUFRUF-01@2
(Font schrift :file "a.ttf")
(layout "a" "b" :font schrift)
```

Er ist ein Wert wie eine Kurve ([[DRAW-01]], [[DRAW-04]]): Er geht durch Bindungen, Records, Listen und Ports, und ein `if` gibt den einen oder den anderen. Eine feste Größe hat er nicht; er ist kein Texel, liegt in keinem Pool ([[COLL-15]]), und ob zwei gleich sind, kennt nur die Bibliothek ([[IFACE-07]]):

```fuga clean value=Satz[1.0|b@-0.5/-0.5]
(defrecord Karte (titel Layout) (n Int))
(let [ks [(Karte :titel (layout "a" :size 1.0) :n 1) (Karte :titel (layout "b" :size 1.0) :n 2)]]
  (match (find ks (fn [k] (= k.n 2)))
    ((Some k) k.titel)
    ((None) (layout ""))))
```

```fuga clean value=Satz[1.0],Satz[1.0|7@-0.5/-0.5]
(defisland a :tick 120 :out [(satz Layout :init (layout "" :size 1.0))] (send (layout "7" :size 1.0) -> satz))
(port a satz)
```

```fuga finding=E-TYP-09@1
(count (pool Layout :capacity 2 :domain :cpu))
```

```fuga clean open=library
(let [l (layout "a")] (= l l))
```

In einem GPU-Körper ist er wie eine Kurve ein Fehler, auch eingefangen ([[GPU-24]], [[GPU-28]]):

```fuga finding=E-GPU-03@2 size=2x1
(let [l (layout "a")]
  (generate (rel 1.0) (fn [p] (let [e (extent l)] e.x))))
```

```fuga finding=E-GPU-03@3 size=2x1
(defrecord Karte (titel Layout) (n Int))
(let [k (Karte :titel (layout "a") :n 1)]
  (generate (rel 1.0) (fn [p] (let [e (extent k.titel)] e.x))))
```

Er bleibt stehen, solange sich Text, Angaben und Schrift nicht ändern ([[INCR-07]]), und in einem Operator mit `:pure` darf er entstehen, auch mit `:font` ([[PURE-18]]). Wo umgebungsfrei verlangt ist, geht er nur ohne `:font`, denn eine Datei liest man ([[PURE-21]]):

```pycon
>>> report('(let [n (+ (prev n 0) 1) s (if (< n 3) "a" "b")] (layout s))')
L S L S  (layout s)
>>> report('(Font schrift :file "a.ttf")\n(layout "a" :font schrift)\n;; @ 2 schrift (Font)')
L S L S  (layout "a" :font schrift)
>>> report('(Font schrift :file "a.ttf")\n(text "a" :font schrift)\n;; === swap 2\n(Font schrift :file "b.ttf")\n(text "a" :font schrift)', size=(4, 2))
L S L S  (text "a" :font schrift)
```

```fuga clean value=Satz[1.0|a@-0.5/-0.5]
(Font schrift :file "a.ttf")
(defop setze [(s String)] -> Layout :pure (layout s :font schrift :size 1.0))
(setze "a")
```

```fuga clean value=Satz[1.0|a@-0.5/-0.5]
(defrecord Wort (s String))
(definterface Setzt [t] (gesetzt [(a t)] -> Layout))
(instance Setzt Wort (gesetzt [w] (layout w.s :size 1.0)))
(gesetzt (Wort :s "a"))
```

```fuga finding=E-FREI-01@4
(Font schrift :file "a.ttf")
(defrecord Wort (s String))
(definterface Setzt [t] (gesetzt [(a t)] -> Layout))
(instance Setzt Wort (gesetzt [w] (layout w.s :font schrift)))
(gesetzt (Wort :s "a"))
```

## Modell

```python
@typer('layout')
def type_layout(node, t):
    parts = named_call('layout', node, t, 1, (), SET_OPTIONS, behind_font(node))
    if parts is not None:
        type_set(parts, t)
    return LAYOUT


def type_set(parts, t):
    """The types of the text and of the options that layout has; behind :font stands no value."""
    (s,), options = parts
    t.expect(STRING, type_of(s, t), s, 'ein Text zum Setzen')
    for word, want in SET_OPTIONS.items():
        if word in options and want is not None:
            t.expect(want, type_of(options[word], t), options[word], word)


READS_BEHIND.append(':font')


@form('layout')
def eval_layout(node, env, run):
    return set_text(*set_values(node, env, run), node)


def set_values(node, env, run):
    """The text and the values of the options, in the order of the text (FAIL-19); behind :font stands no value, but which
    font holds is read."""
    (s,), options = call_parts(node)
    if ':font' in options:
        READ[0](content_of(run.island, text_of(options[':font'])), run)               # None: the one brought along (LETTER-03)
    return evaluate(s, env, run), {word: evaluate(value, env, run) for word, value in options.items() if word != ':font'}


def set_text(s, options, node):
    """The text s as layout sets it."""
    size, width = size_of_signs(options), options.get(':width')
    align, anchor, digits = choices(options)
    if not size > 0.0:
        return Layout(size, (), (0.0, 0.0))                                        # LETTER-28, LETTER-29
    if not math.isfinite(size) or not math.isfinite(no_less(options.get(':line', 1.0))):
        open_question('NR-227', f'layout in Zeile {node.line} mit einer Größe oder einem Zeilenabstand, der nicht endlich ist')

    def fits(signs):
        return width is None or as_float(wide(signs, size, digits)) <= width
    lines = [line for part in paragraphs(s, node) for line in broken(part, fits)]
    step = line_step(size, options.get(':line', 1.0))
    top, signs = top_edge(step * (len(lines) - 1) + whole(size), anchor), []
    for n, line in enumerate(lines):
        x, y = left_edge(wide(line, size, digits), align), top - n * step
        for sign, level in from_left(without_end(line)):
            end = x + advance(sign, size, digits)
            if sign not in WHITE_SPACE:
                signs.append((sign, *map(as_float, (x, y - whole(size), end, y))))
            x = end
    widest = max(wide(line, size, digits) for line in lines)
    return Layout(size, tuple(signs), (as_float(widest), as_float(step * (len(lines) - 1) + whole(size))))
```
