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

Ebenso ein Name im Ausdruck hinter `:resize`:

```fuga open=library size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (if klein :nearest :reset))]
  s)
```

Den Ausdruck prüft er wie jeden anderen. Die Bedingung eines `if` ist auch hier ein `Bool` ([[IF-04]]):

```fuga finding=E-TYP-09@1 size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (if 1 :nearest :reset))]
  s)
```

Hinter `:resize` steht ein `Keyword`. Ein Loch dort ist darum eines, und als Bedingung eines `if` passt derselbe Name nicht mehr ([[TYPE-22]], [[TYPE-35]]):

```fuga finding=E-TYP-10@3 unfinished=1 size=2x1
(let [h _
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize h)]
  (if h s (+ s 1.0)))
```

Ein Wert mit einem anderen Typ ist `E-GROESSE-03` ([[RASTER-73]], [[RASTER-78]]), und aus ihm folgt kein zweiter Befund ([[TYPE-20]]), auch nicht, dass den Parameter von `k` nichts festlegt:

```fuga finding=E-GROESSE-03@2 size=2x1
(let [k (fn [x] x)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize k)]
  s)
```

Ein `raise` nennt kein Keyword, und neben einem Loch bleibt ein anderer Wert keines:

```fuga finding=E-GROESSE-03@1,W-HINWEIS-30@1
(let [s (prev s (fill (pixels 2 1) 0.0) :resize (raise "x"))]
  s)
```

```fuga finding=E-GROESSE-03@1 unfinished=1
(let [s (prev s (fill (pixels 2 1) 0.0) :resize (if true _ 7))]
  s)
```

Literale darin haben auch für einen Swap ihren Typ. In Fassung B steht die 3 in einer Größe und ist Struktur, die 2 hinter `:resize` ist ein Wert. Beide sind ein `Int`, und welches der beiden `mod` das der alten Fassung ist, weiß das Modell nicht ([[SWAP-27]], [[SWAP-54]]):

```fuga clean open=structure ticks=4
(let [n (+ (prev n 0) 1)
      s (prev s (generate (pixels 2 1) (fn [p] p.uv.x)) :resize (if (< (mod n 2) 1) :nearest :reset))]
  (+ (sum s) (smooth (float n) 1.0)))
;; === swap 3
(let [n (+ (prev n 0) 1)
      s (prev s (generate (pixels (mod n 3) 1) (fn [p] p.uv.x)) :resize (if (< (mod n 2) 1) :nearest :reset))]
  (+ (sum s) (smooth (float n) 1.0)))
```

## Modell

Der Prüfer und das Modell lesen ein `prev` mit `:resize` als das `prev` ohne die Angabe, an derselben Stelle, und merken sich, wo `:resize` steht. Ein Wert hinter `:resize`, der kein Keyword ist, wird gelesen und geprüft wie jeder Ausdruck.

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
    def type_prev(node, t):
        got = original(without_resize(node), t)
        if without_resize(node) is not node:
            behind = type_of(node.items[4], t)
            if not unify(KEYWORD, behind, t.trail):          # that is E-GROESSE-03 already (RASTER-73, RASTER-78)
                t.give_up(behind)
        return got
    return type_prev


SCANNERS['prev'] = scanning_resize(SCANNERS['prev'])
TYPERS['prev'] = typing_resize(TYPERS['prev'])
FORMS['prev'] = (lambda original: lambda node, env, run: original(without_resize(node), env, run))(FORMS['prev'])
```
