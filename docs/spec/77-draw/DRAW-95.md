---
type: rule
id: DRAW-95
title: "Eine andere Art zu mischen"
status: decided
decisions:
  - "[[ADR-0104]]"
diagnostic: E-ZEICHNEN-10
---
# DRAW-95 Eine andere Art zu mischen

> Zeigt der Text hinter `:blend` ein anderes Keyword als `:over`, `:add`, `:max` und `:replace`, ist es `E-ZEICHNEN-10`.

Satz S12 aus F5 ([[ADR-0104]], ohne Karte; beantwortet [[NR-05]] mit Antwort 1). Sonst mischte ein Tippfehler still anders, als gemeint war ([[DRAW-43]]):

```fuga finding=E-ZEICHNEN-10@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :mix :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Der Text zeigt das Keyword auch in einem Zweig eines `if`, der nie läuft ([[ADR-0019]]), und hinter einem Namen, den ein `let` daran bindet; ebenso an `draw-strokes`:

```fuga finding=E-ZEICHNEN-10@1 size=2x2
(let [c (< 1 0)] (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend (if c :add :mix) :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

```fuga finding=E-ZEICHNEN-10@3 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(let [art :ueber]
  (draw-strokes (list Spur) :blend art))
```

Die vier Arten sind gültig; auf einem leeren Ziel ist `:add` dasselbe wie `:over`, und im `if` stehen zwei von ihnen:

```pycon
>>> [picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend {art} :fragment (fn [f i] (rgb 1.0 1.0 1.0)))', 2, 2)
...  for art in (':over', ':add', ':max', ':replace', '(if (< 1 0) :add :over)')]
['2x2[1.0;0.375|0.375;0.0]', '2x2[1.0;0.375|0.375;0.0]', '2x2[1.0;0.375|0.375;0.0]', '2x2[1.0;0.375|0.375;0.0]', '2x2[1.0;0.375|0.375;0.0]']
```

Die vier Arten gehen ([[DRAW-43]]):

```fuga clean value=2x2[1.0;0.375|0.375;0.0] size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :add :fragment (fn [f i] 1.0))
```

Ein Name, der an sich selbst gebunden ist, zeigt kein Keyword; er ist `E-KAUSAL-01` ([[CYCLE-01]]):

```fuga finding=E-KAUSAL-01@1 size=2x2
(let [art art] (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend art :fragment (fn [f i] 1.0)))
```

Ein Keyword, das erst im Lauf feststeht, sagt [[DRAW-96]].

## Modell

```python
BLENDS = (':over', ':add', ':max', ':replace')


@rule('DRAW-95')
def other_blend(facts):
    for node in calls_of(facts, lambda head: head in ('draw', 'draw-strokes')):
        options = {} if call_parts(node) is None else call_parts(node)[1]
        other = [k for k in keywords_shown(options[':blend'], facts) if k not in BLENDS] if ':blend' in options else []
        if other:
            yield Finding('E-ZEICHNEN-10', node.line, f'{other[0]} ist keine Art zu mischen; es gibt :over, :add, :max und :replace')


def keywords_shown(node, facts, visited=()):
    """The keywords the text shows as the value here: the one written, through a name a let binds, in the branches of
    an if and as the value of a let."""
    if node.path in visited:
        return []
    visited += (node.path,)
    if is_keyword(node):
        return [node.text]
    if is_name(node):
        e = bound_expression(node, facts)
        return [] if e is None else keywords_shown(e, facts, visited)
    head, parts = built_in(node, facts), let_parts(node)
    if head == 'if':
        return [k for branch in node.items[2:] for k in keywords_shown(branch, facts, visited)]
    return keywords_shown(parts[2][-1], facts, visited) if head == 'let' and parts is not None else []
```
