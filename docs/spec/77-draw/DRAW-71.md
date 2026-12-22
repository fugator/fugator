---
type: rule
id: DRAW-71
title: "random in :fragment"
status: decided
diagnostic: E-ZUFALL-01
decisions:
  - "[[ADR-0094]]"
---
# DRAW-71 `random` in `:fragment`

> Liest kein Salz eines `random` in `:fragment` von `draw` oder `draw-strokes` den ersten Parameter des Slots, ist es `E-ZUFALL-01`.

Satz N57 aus dem Nachtrag vom 19.12.2026, 13:41 UTC ([[ADR-0094]]; [[ADR-0092]], Nachtrag vom 19.12.2026, 12:20 UTC: „`:fragment` kommt mit `draw` im Paket „Zeichnen in 3D“ dazu“). Wie im Delegate von `generate` ([[RAND-08]]): Ohne ein Salz, das `f` liest, gäbe `random` jedem Pixel dieselbe Zahl. Die Beispiele stehen im Körper eines Operators, der das Mesh oder die Striche als Parameter bekommt; der Prüfer prüft den Körper eines Operators auch, wo niemand ihn aufruft ([[ADR-0019]]). Weil `random` den Tick liest, zeichnet jedes dieser Programme in jedem Tick neu, und `check` gibt dazu den Hinweis `W-KOSTEN-02` ([[INCR-28]]).

```fuga finding=E-ZUFALL-01@2,W-KOSTEN-02@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defop bild [(xs (List Spur))] -> Float (let [b (draw-strokes xs :fragment (fn [f s] (rgb (random 1) 0.0 0.0)))] 1.0))
```

```fuga finding=W-KOSTEN-02@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defop bild [(xs (List Spur))] -> Float (let [b (draw-strokes xs :fragment (fn [f s] (rgb (random f.u) 0.0 0.0)))] 1.0))
```

```fuga finding=E-ZUFALL-01@1,W-KOSTEN-02@1 size=2x2
(defop bild [(m (Mesh Vec2))] -> Float (let [b (draw m :fragment (fn [f i] (rgb (random 1) 0.0 0.0)))] 1.0))
```

```fuga finding=W-KOSTEN-02@1 size=2x2
(defop bild [(m (Mesh Vec2))] -> Float (let [b (draw m :fragment (fn [f i] (rgb (random f.x) 0.0 0.0)))] 1.0))
```

Ein `random` außerhalb von `:fragment` geht diese Regel nichts an ([[RAND-08]] sagt, was dort gilt):

```fuga finding=W-KOSTEN-02@2 value=1.0 size=2x2
(defop zahl [(x Float)] -> Float (random x))
(defop bild [(m (Mesh Vec2))] -> Float (let [b (draw m :fragment (fn [f i] (rgb (random f.x) 0.0 0.0)))] 1.0))
1.0
```

Zeichnet es nur im Körper eines `every-when`, gibt es auch den Hinweis nicht ([[INCR-30]]):

```fuga clean size=2x2
(defop bild [(m (Mesh Vec2))] -> Float (let [b (every-when true (draw m :fragment (fn [f i] (rgb (random f.x) 0.0 0.0))))] 1.0))
```

Liest das Salz einen Namen, den in `:fragment` etwas anderes als ein `let` bindet, folgt der Prüfer dem nicht und hält an (Kasten `salt-reads` in [[RAND-08]]); den Hinweis gibt [[FN-20]]:

```fuga finding=W-HINWEIS-03@1,W-KOSTEN-02@1 open=salt-reads size=2x2
(defop bild [(m (Mesh Vec2))] -> Float (let [b (draw m :fragment (fn [f i] (let [g (fn [y] (random y))] (rgb (g f.x) 0.0 0.0))))] 1.0))
```

Ein Salz, das `f` liest, genügt, auch neben einem, dem der Prüfer nicht folgt; ein Salz, das gerechnet wird, ohne `f` zu lesen, genügt nicht:

```fuga finding=W-HINWEIS-03@1,W-KOSTEN-02@1 size=2x2
(defop bild [(m (Mesh Vec2))] -> Float (let [b (draw m :fragment (fn [f i] (let [g (fn [y] (random y f.x))] (rgb (g 1.0) 0.0 0.0))))] 1.0))
```

```fuga finding=E-ZUFALL-01@1,W-KOSTEN-02@1 size=2x2
(defop bild [(m (Mesh Vec2))] -> Float (let [b (draw m :fragment (fn [f i] (rgb (random (+ 1 2)) 0.0 0.0)))] 1.0))
```

## Modell

```python
@rule('DRAW-71')
def random_in_fragment(facts):
    found = {}
    for call_node in calls_of(facts, lambda head: head in ('draw', 'draw-strokes')):
        parts = call_parts(call_node)
        fn = delegate_fn(parts[1][':fragment'], facts) if parts is not None and ':fragment' in parts[1] else None
        for node in calls_of(facts, lambda head: SITES.get(head) == 'random') if fn is not None else ():
            if not lies_in(node.path, fn.path):
                continue
            reads = [reads_first(s, fn, facts) for s in node.items[1:]]
            if None in reads and True not in reads:
                leave_open(facts, 'salt-reads', f'ob das Salz in Zeile {node.line} den ersten Parameter liest')
            elif True not in reads:
                found[node.path] = Finding('E-ZUFALL-01', node.line, f'{node.items[0].text} in :fragment gibt jedem Pixel dieselbe Zahl; ein Salz, das den ersten Parameter liest, etwa f.u')
    yield from found.values()
```
