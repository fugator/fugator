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

Im Dokument stand neben `(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))` das Beispiel `(for-each [s strokes :key (zaehle)] s)` mit `E-REIN-01`. Ob ein Operator Zustand hat, leitet das Modell nicht ab (Kasten `derived` in [[52-defop]]):

```fuga clean open=derived
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(for-each [s [1 2] :key (zaehle)] (prev s 0))
```

Eine Wirkung hinter `:key` wäre `E-REIN-02`; Wirkungen kennt das Modell nicht (Kasten `effects` in [[30-names]]).

## Modell

Zustand ist, was [[ADR-0042]] Z1 so nennt: ein `prev` auf einen Namen, den der `for-each` bindet, ein `every-when`, `(entered?)` in einem eigenen Zweig und ein Operator mit Zustand.

```python
@rule('COLL-58')
def state_in_key(facts):
    for node in facts.notes.get('for-eachs', []):
        key = each_parts(node)[1].get(':key')
        if key is None:
            continue
        for p in facts.notes.get('prevs', []):
            if lies_in(p.place, key.path) and (p.target is None or p.target.binding is None
                                               or lies_in(p.target.binding.place, node.path)):
                yield Finding('E-REIN-01', p.line, 'Zustand im Ausdruck hinter :key: prev')
        for n in facts.notes.get('every-whens', []):
            if lies_in(n.path, key.path):
                yield Finding('E-REIN-01', n.line, 'Zustand im Ausdruck hinter :key: every-when')
        for e in facts.notes.get('entered', []):
            if lies_in(e.path, key.path) and branch_between(key, e):
                yield Finding('E-REIN-01', e.line, 'Zustand im Ausdruck hinter :key: (entered?) in einem eigenen Zweig')
        for call_, defop in operator_calls(facts):
            if lies_in(call_.path, key.path) and in_body(defop, state_places(facts), facts):
                not_modelled('derived', f'{defop.items[1].text} in Zeile {call_.line} hinter :key kann Zustand haben')
```
