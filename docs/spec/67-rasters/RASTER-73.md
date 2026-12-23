---
type: rule
id: RASTER-73
title: "Was hinter :resize nicht stehen kann"
status: decided
diagnostic: E-GROESSE-03
decisions:
  - "[[ADR-0104]]"
---
# RASTER-73 Was hinter `:resize` nicht stehen kann

> Ein anderer Wert hinter `:resize` ist `E-GROESSE-03`, ebenso `:resize` an einer Zelle, in der kein Raster liegt.

Satz S25 aus F9 ([[ADR-0104]], ohne Karte; beantwortet [[NR-82]]). `:linear` ist die Vorgabe ohne `:resize` ([[RASTER-58]]) und kein Wort von `sample`:

```fuga finding=E-GROESSE-03@1 size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize :linear)]
  s)
```

Der Prüfer sieht den Wert, wo der Text ihn zeigt, wie hinter `:blend` ([[DRAW-95]]): hinter einem Namen, den ein `let` bindet, und in jedem Zweig eines `if` oder `match`, auch einem, der nie läuft ([[ADR-0019]]). Eine Zahl ist ein anderer Wert:

```fuga finding=E-GROESSE-03@2 size=2x1
(let [art :linear
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize art)]
  s)
```

```fuga finding=E-GROESSE-03@2 size=2x1
(let [c (< 1 0)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (if c :nearest :linear))]
  s)
```

```fuga finding=E-GROESSE-03@2 size=2x1
(let [c (< 1 0)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (if c :linear :nearest))]
  s)
```

```fuga finding=E-GROESSE-03@1 size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize 1)]
  s)
```

```fuga finding=E-GROESSE-03@1 size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (let [k :linear] k))]
  s)
```

An einen Namen gebunden, als Wert eines `let` oder in beiden Zweigen geht es:

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (let [k :reset] k))]
  s)
```

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [art :nearest
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize art)]
  s)
```

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [c (< 1 0)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (if c :nearest :reset))]
  s)
```

Was erst im Lauf hinter `:resize` steht, etwa was ein Aufruf gibt, sagt kein Satz; dort hält das Modell an ([[NR-106]]):

```fuga clean open=NR-106 size=2x1
(let [art (fn [k] k)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (art :nearest))]
  s)
```

Zeigt der Text daneben einen anderen Wert, ist es schon deshalb `E-GROESSE-03`:

```fuga finding=E-GROESSE-03@3 size=2x1
(let [art (fn [k] k)
      c (< 1 0)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (if c (art :nearest) :linear))]
  s)
```

Eine Zahl, eine Farbe oder ein Fall ist kein Raster:

```fuga finding=E-GROESSE-03@1
(let [s (prev s 0.0 :resize :nearest)]
  s)
```

```fuga finding=E-GROESSE-03@1
(let [s (prev s (rgb 1.0 0.0 0.0) :resize :reset)]
  s)
```

```fuga finding=E-GROESSE-03@2
(defenum Ampel (Rot) (Gelb) (Gruen))
(let [s (prev s (Rot) :resize :nearest)]
  s)
```

Liegt in der Zelle eine Liste ohne Raster, ist es derselbe Fehler; ein Raster in einer Liste geht:

```fuga finding=E-GROESSE-03@1
(let [s (prev s (list 1.0) :resize :nearest)]
  s)
```

```fuga clean value=[2x1[1.0;1.0]] size=2x1
(let [s (prev s (list (generate (rel 1.0) (fn [p] 1.0))) :resize :nearest)]
  s)
```

Ein Record, der sich selbst enthält, ist `E-TYP-15` ([[TYPE-11]]); ein Raster hat er deshalb nicht:

```fuga finding=E-TYP-15@1,E-GROESSE-03@2 size=2x1
(defrecord L (xs (Option L)) (r Int))
(let [s (prev s (L :xs (None) :r 1) :resize :nearest)] s.r)
```

## Modell

```python
RESIZES = (':nearest', ':reset')


def values_shown(node, facts, visited=()):
    """What the text shows as the value here: the literal written, through a name a let binds, in each branch of an if
    or a match and as the value of a let; None for a part whose value only the run gives."""
    if node.path in visited:
        return []
    visited += (node.path,)
    if is_keyword(node) or no_size(node):
        return [node]
    if is_name(node):
        e = bound_expression(node, facts)
        return [None] if e is None else values_shown(e, facts, visited)
    head = built_in(node, facts)
    if head not in ('if', 'match', 'let'):
        return [None]
    if head == 'if':
        ends = node.items[2:]
    elif head == 'match':                                 # one not written as a match has no branches here,
        ends = [branch for _, branch in (match_parts(node) or ((), ()))[1]]
    else:                                                 # and a let not written as one ends in itself, so it shows nothing
        ends = [(let_parts(node) or ((), (), [node]))[2][-1]]
    return [v for end in ends for v in values_shown(end, facts, visited)]


def not_resizes(shown):
    """Of the values behind :resize that the text shows, those that are neither :nearest nor :reset."""
    return [v for v in shown if v is not None and not (is_keyword(v) and v.text in RESIZES)]


def holds_raster(typ, t, met=()):
    """Does a raster lie in a value of this type: the value itself, an element or a part of it?"""
    typ = resolved(typ)
    if not isinstance(typ, Con) or typ.name in met:
        return False
    parts = [*typ.args, *(part for of in PARTS for part in of(typ, t) or ())]
    return bool(shape(typ)) or any(holds_raster(part, t, (*met, typ.name)) for part in parts)


@rule('RASTER-73')
def resize_fault(facts):
    t = typing(facts)
    for node in facts.notes.get('resizes', []):
        r, cell = node.items[4], final_type(node.items[2], t)
        other = not_resizes(values_shown(r, facts))
        if other:
            yield Finding('E-GROESSE-03', r.line, f'hinter :resize steht :nearest oder :reset, nicht {text_of(other[0])}')
        elif cell != ANY and not holds_raster(cell, t):
            yield Finding('E-GROESSE-03', node.line, f':resize an einer Zelle, in der kein Raster liegt, sondern {show_type(cell)}')


def resize_in_run(facts):
    """What stands behind :resize only in the run, no sentence says (NR-106)."""
    for node in facts.notes.get('resizes', []):
        shown = values_shown(node.items[4], facts)
        if None in shown and not not_resizes(shown):
            leave_open(facts, 'NR-106', f'was hinter :resize in Zeile {node.items[4].line} erst im Lauf steht')


AFTER.append(resize_in_run)
```
