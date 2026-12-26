---
type: rule
id: RASTER-70
title: ":resize an einer Zelle"
status: decided
decisions:
  - "[[ADR-0104]]"
---
# RASTER-70 `:resize` an einer Zelle

> `(prev e start :resize r)` nennt, wie die Zelle umrechnet, wenn sich die Größe eines Rasters in ihr ändert: `r` ist `:nearest` oder `:reset`.

Satz S22 aus F9 ([[ADR-0104]], ohne Karte; beantwortet [[NR-82]]). Sonst ist es ein `prev` wie jedes ([[PREV-01]]); bleibt die Größe gleich, ändert `:resize` nichts. Bei 2 × 1:

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize :nearest)]
  s)
```

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[3.0;3.0] ticks=3 size=2x1
(let [s (+ (prev s (generate (rel 1.0) (fn [p] 0.0)) :resize :reset) 1.0)]
  s)
```

Ohne `:resize` ist es dasselbe:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[3.0;3.0] ticks=3 size=2x1
(let [s (+ (prev s (generate (rel 1.0) (fn [p] 0.0))) 1.0)]
  s)
```

Wie die Zelle mit `:nearest` und mit `:reset` umrechnet, sagen [[RASTER-71]] und [[RASTER-72]]; im Modell hat ein Lauf eine Bezugsgröße, darum zeigt es [[RASTER-77]] mit einer Funktion. Was hinter `:resize` sonst stehen kann, sagt [[RASTER-73]].

Schreibt das Programm in die Zelle nur sie selbst, hält sie ihren Startwert:

```fuga clean value=2x1[0.5;0.5],2x1[0.5;0.5] ticks=2 size=2x1
(let [r (prev r (fill (rel 1.0) 0.5) :resize :nearest)]
  r)
```

Ein Name darin, den der Prüfer nicht kennt, hält an wie überall:

```fuga finding=E-GROESSE-03@1 open=library
(prev x 1.0 :resize :keep)
```

Auch hinter `:resize` steht ein Ausdruck mit einem Typ. Was darin nicht passt, meldet der Prüfer; ob es ein Keyword ist, sagt [[RASTER-73]]:

```fuga finding=E-TYP-09@2
(let [s (prev s (fill (pixels 2 1) 0.0)
          :resize (if (+ 1 true) :nearest :reset))]
  s)
```

```fuga finding=E-GROESSE-03@1,W-HINWEIS-30@1
(let [s (prev s (fill (pixels 2 1) 0.0) :resize (raise "x"))]
  s)
```

```fuga finding=E-GROESSE-03@1 unfinished=1
(let [s (prev s (fill (pixels 2 1) 0.0) :resize (if true _ 7))]
  s)
```

## Modell

Der Prüfer und das Modell lesen ein `prev` mit `:resize` als das `prev` ohne die Angabe, an derselben Stelle, und merken sich, wo `:resize` steht. Ein Wert hinter `:resize`, der kein Keyword ist, wird gelesen wie jeder Ausdruck.

```python
def without_resize(node):
    """A prev with :resize as the prev without it, at the same place; any other node as it is."""
    if len(node.items) == 5 and text_of(node.items[3]) == ':resize':
        return Seq(node.open, node.items[:3], node.line, node.path)
    return node


def scanning_resize(original):
    def scan_prev(node, scope, owner, facts):
        if without_resize(node) is not node:
            facts.note('resizes', node)
            if not is_keyword(node.items[4]):
                scan(node.items[4], scope, owner, facts)
        original(without_resize(node), scope, owner, facts)
    return scan_prev


def typing_resize(original):
    """What stands behind :resize has a type like any expression; what is no keyword there, RASTER-73 and RASTER-78 say."""
    def type_prev(node, t):
        if without_resize(node) is not node and not is_keyword(node.items[4]):
            got, shown = type_of(node.items[4], t), values_shown(node.items[4], t.facts)
            if None in shown or not_resizes(shown):
                t.give_up(got)
            else:
                t.expect(KEYWORD, got, node.items[4], 'hinter :resize')
        return original(without_resize(node), t)
    return type_prev


SCANNERS['prev'] = scanning_resize(SCANNERS['prev'])
TYPERS['prev'] = typing_resize(TYPERS['prev'])
FORMS['prev'] = (lambda original: lambda node, env, run: original(without_resize(node), env, run))(FORMS['prev'])
```
