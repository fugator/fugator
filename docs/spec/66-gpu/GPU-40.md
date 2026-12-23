---
type: rule
id: GPU-40
title: "sample mit Filter auf Int, Bool, Enum"
status: decided
diagnostic: E-GPU-14
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-40 sample mit Filter auf Int, Bool, Enum

> Ein `sample` mit Filter auf einem Raster aus `Int`, `Bool` oder einem Enum ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`sample` mit Filter auf `Int`, `Bool`, Enum“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 15 von kern 9.2 ([[ADR-0058]]), mit dem neuen Code `E-GPU-14`; der Ausweg ist `texel` oder `:filter :nearest`. `(sample maske (vec2 0.5 0.5))` mit dem Texel-Typ `Bool`; mit `:filter :nearest` geht es, hier an der Mitte des zweiten Texels, wo kein Gleichstand zwischen zwei Texeln entsteht ([[RASTER-61]]):

```fuga finding=E-GPU-14@2 size=2x1
(let [maske (generate (rel 1.0) (fn [p] (< p.uv.x 0.5)))]
  (sample maske (vec2 0.5 0.5)))
```

```fuga clean value=gpu[false] size=2x1
(let [maske (generate (rel 1.0) (fn [p] (< p.uv.x 0.5)))]
  (sample maske (vec2 0.75 0.5) :filter :nearest))
```

Der Prüfer sieht den Texel-Typ, wo der Text ihn zeigt: an einem Literal, einem Vergleich, `not`, `p.px` und `p.size`, durch Rechnungen, `select`, `if`, `let` und Namen hindurch, an einem Raster aus `generate` und an dem Startwert eines `prev`:

```fuga finding=E-GPU-14@2 size=2x1
(let [b (prev b (generate (rel 1.0) (fn [p] (let [n p.px.x] (if true (+ n 1) 0)))))]
  (sample (select (< 0 b) b b) (vec2 0.5 0.5)))
```

Ein Raster von `Bool` zeigt sich an seinem Literal:

```fuga finding=E-GPU-14@1 size=2x1
(sample (generate (rel 1.0) (fn [p] true)) (vec2 0.5 0.5))
```

```fuga clean value=gpu[1.5] size=2x1
(let [b (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) 0.5)))]
  (sample b (vec2 0.5 0.5)))
```

Einem Namen folgt er dabei nur einmal; auch in einem Kreis, den [[CYCLE-01]] meldet, findet er den Typ an der anderen Seite:

```fuga finding=E-GPU-14@1,E-KAUSAL-01@1 size=2x1
(let [a (prev a b) b (+ a (generate (rel 1.0) (fn [p] 1)))] (sample a (vec2 0.5 0.5)))
```

An einem `if` und einem Texel-Operator reicht ihm ein Zweig oder ein Argument, das den Typ zeigt; an einem `let` sieht er auf den Körper:

```fuga finding=E-GPU-14@2 size=2x1
(let [g (fn [p] 1)]
  (sample (if true (generate (rel 1.0) (fn [p] 1)) (generate (rel 1.0) g)) (vec2 0.5 0.5)))
```

```fuga finding=E-GPU-14@2 size=2x1
(let [g (fn [p] 1)]
  (sample (+ (generate (rel 1.0) (fn [p] 1)) (generate (rel 1.0) g)) (vec2 0.5 0.5)))
```

```fuga finding=E-GPU-14@1 size=2x1
(sample (let [a 1] (generate (rel 1.0) (fn [p] a))) (vec2 0.5 0.5))
```

Steht als Delegate ein Name, sieht er den Typ nicht; beim Rechnen hält das Modell dann an ([[RASTER-49]]):

```fuga clean open=raster-signatures size=2x1
(let [g (fn [p] 1)]
  (sample (generate (rel 1.0) g) (vec2 0.5 0.5)))
```

Ist der Delegate nicht als `fn` geschrieben, ist das `E-FORM-03` ([[FORM-01]]), und an ihm zeigt der Text keine Art:

```fuga finding=E-FORM-03@1
(sample (generate (vox 2 2 1) (fn rel [p] true)) (vec2 0.5 0.5))
```

## Modell

```python
@rule('GPU-40')
def filter_over_whole_texels(facts):
    for node in facts.notes.get('sample', []):
        if ':filter' not in call_parts(node)[1] and kind_shown(node.items[1], facts) in (int, bool):
            yield Finding('E-GPU-14', node.line, 'sample mit Filter über Int, Bool oder Enum; texel oder :filter :nearest')


def kind_shown(node, facts, seen=()):
    """The kind of a value, or of the texels of a raster, where the text shows it; None where it does not."""
    if node.path in seen:
        return None
    seen += (node.path,)
    if is_number(node):
        return float if '.' in node.text else int
    if is_bool(node):
        return bool
    if begins_with_name(node):
        return int if node.text.split('.')[1] in ('px', 'size') else None
    if is_name(node):
        e = bound_expression(node, facts)
        return None if e is None else kind_shown(e, facts, seen)
    node = as_read(node, facts)
    head = built_in(node, facts)
    args = node.items[1:] if is_call(node) else ()
    if head in ('<', '=', 'not'):
        return bool
    if head == 'generate' and len(args) == 2 and built_in(args[1], facts) == 'fn' and fn_parts(args[1]) is not None:
        return kind_shown(fn_parts(args[1])[1][-1], facts, seen)
    if head in ('if', 'select'):
        args = args[1:]
    if head == 'prev':
        args = args[1:]
    if head == 'let':
        parts = let_parts(node)
        args = () if parts is None else (parts[2][-1],)
    if head in OPERATORS or head in ('if', 'select', 'prev', 'let'):
        return next((k for k in (kind_shown(a, facts, seen) for a in args) if k is not None), None)
    return None
```
