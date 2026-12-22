---
type: rule
id: RASTER-22
title: "Wann zwei Größen beim Übersetzen verschieden sind"
status: decided
diagnostic: E-GROESSE-01
decisions:
  - "[[ADR-0058]]"
---
# RASTER-22 Wann zwei Größen beim Übersetzen verschieden sind

> Zwei Größen stehen beim Übersetzen als verschieden fest, wenn ihre Dimensionen verschieden sind und keine null ist, oder wenn beide `(rel …)` oder beide `(vox …)` mit verschiedenen Zahlen im Text sind; dann ist es `E-GROESSE-01`.

Satz N22 zu P8, Karte 10 „A: Nach dem Text“ ([[ADR-0058]]). F06 mit `generate` statt `fill`:

```fuga finding=E-GROESSE-01@2 size=4x2
(let [f (fn [p] 1.0)]
  (+ (generate (rel 1.0) f) (generate (rel 0.5) f)))
```

Durch einen Namen und `size-of` hindurch, und an `select`:

```fuga finding=E-GROESSE-01@3 size=4x2
(let [a (generate (rel 1.0) (fn [p] 1.0))
      b (generate (rel 0.5) (fn [p] 1.0))]
  (select (< 0.5 a) a (generate (size-of b) (fn [p] 2.0))))
```

Zwei `(vox …)`, die sich in einer Zahl im Text unterscheiden, auch wenn beide Seiten nach [[RASTER-20]] gleich groß wären:

```fuga finding=E-GROESSE-01@1
(+ (generate (vox 0 2 2) (fn [p] 1.0)) (generate (vox 1 2 2) (fn [p] 1.0)))
```

Dieselbe Zahl, anders geschrieben, ist keine andere Zahl:

```fuga clean value=2x1[2.0;2.0] size=4x2
(+ (generate (rel 0.5) (fn [p] 1.0)) (generate (rel 0.50) (fn [p] 1.0)))
```

Steht kein Literal da, prüft erst die Laufzeit ([[RASTER-24]]):

```fuga clean value=2x1[2.0;2.0] size=4x2
(let [k 0.5]
  (+ (generate (rel k) (fn [p] 1.0)) (generate (rel 0.5) (fn [p] 1.0))))
```

Auch an einem `defop`, das ein Raster bekommt ([[RASTER-31]]):

```fuga finding=E-GROESSE-01@2 size=4x2
(defop plus [(x Float) (y Float)] -> Float (+ x y))
(plus (generate (rel 1.0) (fn [p] 1.0)) (generate (rel 0.5) (fn [p] 1.0)))
```

Die Größe eines Rasters, das ein Operator, ein `select` oder ein `defop` gibt, ist die Größe des Rasters, das in ihn eingeht:

```fuga finding=E-GROESSE-01@1 size=2x1
(+ (* 2.0 (generate (rel 0.5) (fn [p] 1.0))) (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga finding=E-GROESSE-01@1 size=2x1
(+ (select true (generate (rel 0.5) (fn [p] 1.0)) 0.0) (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga finding=E-GROESSE-01@2 size=2x1
(defop f [(x Float)] -> Float (* 2.0 x))
(+ (f (generate (rel 0.5) (fn [p] 1.0))) (generate (rel 1.0) (fn [p] 1.0)))
```

## Modell

```python
@rule('RASTER-22')
def sizes_differ(facts):
    for node in lifting_sites(facts):
        args = [a for a in node.items[1:] if shows_raster(a, facts)]
        sources = [s for s in (size_source(a, facts) for a in args) if s is not None]
        if len({shown(a, facts) for a in args}) > 1 or any(different(s, t) for s in sources for t in sources):
            yield Finding('E-GROESSE-01', node.line, 'zwei Raster verschiedener Größe; umgerechnet wird nur am Ausgang')


def lifting_sites(facts):
    """The calls at which rasters are lifted: of a texel operator, of select, of a defop."""
    return ([node for node, head in facts.notes.get('calls', []) if built_in(node, facts) in OPERATORS]
            + facts.notes.get('select', []) + [call for call, defop in operator_calls(facts)])


def different(s, t):
    """Two (rel …) or two (vox …) with different numbers in the text; two (pixels …) RASTER-22 does not name (NR-107)."""
    return s.items[0].text == t.items[0].text != 'pixels' and any(
        is_number(a) and is_number(b) and number_of(a) != number_of(b) for a, b in zip(s.items[1:], t.items[1:]))
```
