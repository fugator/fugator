---
type: rule
id: COLL-58
title: "Zustand hinter :key ist ein Fehler"
status: decided
diagnostic: E-REIN-01
decisions:
  - "[[ADR-0052]]"
---
# COLL-58 Zustand hinter `:key` ist ein Fehler

> Zustand im Ausdruck hinter `:key` ist `E-REIN-01`, eine Wirkung dort `E-REIN-02`.

N18 ([[ADR-0052]], Karte zu P6). Der Ausdruck hinter `:key` bestimmt, zu welchem Element ein Wert gehört; eine Zelle darin hätte kein Element, zu dem sie gehört:

```fuga finding=E-REIN-01@1
(for-each [x [1 2] :key (prev x 0)] (prev x 0))
```

```fuga finding=E-REIN-01@1
(for-each [x [1 2] :key (every-when true x)] (prev x 0))
```

Ebenso `(entered?)` in einem eigenen Zweig des Ausdrucks:

```fuga finding=E-REIN-01@1
(for-each [x [1 2] :key (if (< x 2) (if (entered?) 1 0) 2)] (prev x 0))
```

Lesen bleibt erlaubt, auch einen Namen von außerhalb:

```fuga clean value=[0|0],[1|2]
(let [versatz 10]
  (for-each [x [1 2] :key (+ x versatz)] (prev x 0)))
```

Ein `prev` über einem Ausdruck ohne Namen hat seinen Kontext am Ort des `prev` ([[PREV-02]]) und ist eine Zelle im Ausdruck:

```fuga finding=E-REIN-01@1,W-ZUSTAND-03@1
(for-each [x [1 2] :key (prev (* x 2) 0)] (prev x 0))
```

Ein `prev` auf einen Namen von außerhalb liest dessen Zelle. Hier ändern sich die Schlüssel in Tick 1 mit `(prev c 0)`, und beide Elemente beginnen neu:

```fuga clean value=[0|0],[0|0],[1|2],[1|2]
(let [c 10]
  (for-each [x [1 2] :key (+ x (prev c 0))] (prev x 0)))
```

Im Dokument stand neben `(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))` das Beispiel `(for-each [s strokes :key (zaehle)] s)` mit `E-REIN-01`. Ob ein Operator Zustand hat, leitet der Prüfer ab ([[DEFOP-19]]), und der Befund steht am Aufruf `(zaehle)` in Zeile 2 ([[PURE-10]]):

```fuga finding=E-REIN-01@2
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(for-each [s [1 2] :key (zaehle)] (prev s 0))
```

Ein Operator, der `(entered?)` nur liest, liest an der Stelle seines Aufrufs ([[DEFOP-17]]). In einem eigenen Zweig des Ausdrucks ist das Bit Zustand dieses Zweigs, wie bei `(entered?)` selbst (kern 4.4 Nr. 1 und Nr. 5):

```fuga finding=E-REIN-01@2
(defop frisch [] -> Bool (entered?))
(for-each [x [1 2] :key (if (< x 2) (if (frisch) 1 0) 2)] (prev x 0))
```

Außerhalb eines eigenen Zweigs liest er, wo der `for-each` steht, denn der Ausdruck hinter `:key` gehört nicht zum Körper ([[48-for-each]]). Hier ändern sich die Schlüssel in Tick 1, und beide Elemente beginnen neu:

```fuga clean value=[0|0],[0|0],[1|2]
(defop frisch [] -> Bool (entered?))
(for-each [x [1 2] :key (+ x (if (frisch) 0 10))] (prev x 0))
```

Liest `(entered?)` oder ein Aufruf von `frisch` im Ausdruck das Bit eines Elements, im Körper eines `for-each` darin, ist offen, ob dieser `for-each` Zustand im Körper hat ([[NR-57]]), und das Modell hält an:

```fuga clean open=NR-57
(for-each [x [1 2] :key (+ x (count (for-each [y [1 2]] (entered?))))] (prev x 0))
```

```fuga clean open=NR-57
(defop frisch [] -> Bool (entered?))
(for-each [x [1 2] :key (+ x (count (for-each [y [1 2]] (frisch))))] (prev x 0))
```

Liegt dieser `for-each` in einem `fn` im Ausdruck, hat der `fn` Zustand ([[FN-12]]), und das ist Zustand im Ausdruck. Wie bei einem `prev` in einem `fn` dort gibt es zwei Befunde in Zeile 2, E-REIN-01 für den `fn` und E-REIN-01 für den Ausdruck:

```fuga finding=E-REIN-01@2,E-REIN-01@2
(defop frisch [] -> Bool (entered?))
(for-each [x [1 2] :key (let [g (fn [] (count (for-each [y [1 2]] (frisch))))] (g))] (prev x 0))
```

Hätte ein Operator Zustand nur über das Bit eines Elements, ist offen, ob er Zustand hat ([[NR-57]]), und das Modell hält an:

```fuga clean open=NR-57
(defop neu [] -> (List Bool) (for-each [y [1 2]] (entered?)))
(for-each [x [1 2] :key (count (neu))] (prev x 0))
```

Ein Operator mit Zustand außerhalb des Ausdrucks zählt nicht:

```fuga clean value=[1|1],[3|4],[4|5],[5|6]
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [n (zaehle)]
  (for-each [x [1 2] :key x] (+ (prev x 0) n)))
```

Eine Wirkung hinter `:key` wäre `E-REIN-02`; als unrein meldet das Modell keine Wirkung ([[PURE-06]]), und an jeder hält es an ([[62-effects]]).

## Modell

Zustand ist, was [[ADR-0042]] Z1 so nennt: ein `prev` auf einen Namen, den der `for-each` oder ein `let` in ihm bindet, oder über einem Ausdruck ohne Namen (`own_cell` in [[64-collections]]), ein `every-when`, `(entered?)` in einem eigenen Zweig und ein Operator mit Zustand. Ein Operator, der an der Stelle seines Aufrufs liest, zählt in einem eigenen Zweig wie `(entered?)` dort. Liest `(entered?)` oder ein solcher Aufruf im Ausdruck das Bit eines Elements, im Körper eines `for-each` darin, oder hätte ein Operator Zustand nur über das Bit eines Elements, hält der Prüfer an ([[NR-57]]): Ob ein `for-each` damit Zustand im Körper hat, sagt kein Satz, und für den Ausdruck hinter `:key` nennen ihn weder Z5 noch F1 aus [[ADR-0042]]. Liegt der Element-Körper in einem `fn` im Ausdruck, entscheidet F1 für den `fn` ([[FN-12]]), und sein Zustand ist Zustand im Ausdruck, wie ein `prev` in einem `fn` dort.

```python
@rule('COLL-58')
def state_in_key(facts):
    for node in facts.notes.get('for-eachs', []):
        key = each_parts(node)[1].get(':key')
        if key is None:
            continue
        for p in facts.notes.get('prevs', []):
            if lies_in(p.place, key.path) and own_cell(p, node):
                yield Finding('E-REIN-01', p.line, 'Zustand im Ausdruck hinter :key: prev')
        for n in facts.notes.get('every-whens', []):
            if lies_in(n.path, key.path):
                yield Finding('E-REIN-01', n.line, 'Zustand im Ausdruck hinter :key: every-when')
        for n, what in library_cells(facts):
            if lies_in(n.path, key.path):
                yield Finding('E-REIN-01', n.line, f'Zustand im Ausdruck hinter :key: {what}')
        for e in facts.notes.get('entered', []):
            if lies_in(e.path, key.path) and branch_between(key, e, facts):
                yield Finding('E-REIN-01', e.line, 'Zustand im Ausdruck hinter :key: (entered?) in einem eigenen Zweig')
            elif lies_in(e.path, key.path) and element_between(key, e):
                leave_open(facts, 'NR-57', f'(entered?) in Zeile {e.line} hinter :key liest das Bit eines Elements')
        for call_, cell, read, element in derived(facts):
            if lies_in(call_.path, key.path):
                if cell is not None:
                    yield Finding('E-REIN-01', call_.line, f'Zustand im Ausdruck hinter :key: ein Operator mit Zustand, {cell}')
                elif read is not None and (branch_between(key, call_, facts) or fn_with_bit(key, call_, facts)):
                    yield Finding('E-REIN-01', call_.line, f'Zustand im Ausdruck hinter :key: das Bit eines eigenen Zweigs oder eines fn darin, über {read}')
                elif read is not None and element_between(key, call_):
                    leave_open(facts, 'NR-57', f'({call_.items[0].text}) in Zeile {call_.line} hinter :key liest das Bit eines Elements, über {read}')
                elif element is not None:
                    leave_open(facts, 'NR-57', f'ob der Operator in Zeile {call_.line} hinter :key Zustand hat: {element}')
```
